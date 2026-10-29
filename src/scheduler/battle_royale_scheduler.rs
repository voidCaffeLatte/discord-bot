use crate::presentation::battle_royale_announcer::BattleRoyaleAnnouncer;
use application::use_case::finish_battle_royale_use_case::{
    FinishBattleRoyaleUseCase, FinishOutcome,
};
use application::use_case::list_battle_royale_venues_use_case::ListBattleRoyaleVenuesUseCase;
use application::use_case::open_battle_royale_use_case::OpenBattleRoyaleUseCase;
use chrono::Utc;
use dashmap::DashSet;
use serenity::all::Http;
use std::sync::Arc;
use std::time::Duration;
use tracing::info;

pub struct BattleRoyaleScheduler {
    list_battle_royale_venues_use_case: Arc<ListBattleRoyaleVenuesUseCase>,
    open_battle_royale_use_case: Arc<OpenBattleRoyaleUseCase>,
    finish_battle_royale_use_case: Arc<FinishBattleRoyaleUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    guild_ids_being_held: DashSet<String>,
}

impl BattleRoyaleScheduler {
    /// How often the schedule is checked. Both the battle and the round following it are therefore
    /// held within one interval of the battle hour rather than exactly on it.
    const TICK_INTERVAL: Duration = Duration::from_secs(30);

    pub fn new(
        list_battle_royale_venues_use_case: Arc<ListBattleRoyaleVenuesUseCase>,
        open_battle_royale_use_case: Arc<OpenBattleRoyaleUseCase>,
        finish_battle_royale_use_case: Arc<FinishBattleRoyaleUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    ) -> Self {
        Self {
            list_battle_royale_venues_use_case,
            open_battle_royale_use_case,
            finish_battle_royale_use_case,
            battle_royale_announcer,
            guild_ids_being_held: DashSet::new(),
        }
    }

    /// Every guild is worked through on a task of its own, so that a battle taking minutes to be
    /// generated never delays the guilds whose rounds are ready.
    pub async fn run(self: Arc<Self>, http: Arc<Http>) {
        loop {
            tokio::time::sleep(Self::TICK_INTERVAL).await;

            let battle_royale_venues = match self
                .list_battle_royale_venues_use_case
                .run(&Utc::now())
                .await
            {
                Ok(battle_royale_venues) => battle_royale_venues,
                Err(error) => {
                    // The venues are looked up afresh on the next tick, so a lookup that fails only
                    // delays the guilds by one interval
                    self.battle_royale_announcer
                        .report_error(
                            &anyhow::Error::new(error)
                                .context("Failed to list the battle royale venues"),
                        )
                        .await;
                    continue;
                }
            };

            for battle_royale_venue in battle_royale_venues {
                let guild_id = battle_royale_venue.guild_id().to_string();

                // A guild whose turn is still running is left to finish it, rather than being given
                // a second task that would only wait on the first and then post out of order
                if !self.guild_ids_being_held.insert(guild_id.clone()) {
                    continue;
                }

                let scheduler = self.clone();
                let http = http.clone();
                tokio::spawn(async move {
                    let _guild_being_held = GuildBeingHeld {
                        scheduler: scheduler.clone(),
                        guild_id: guild_id.clone(),
                    };

                    scheduler.hold_battle_royale(&http, &guild_id).await;
                });
            }
        }
    }

    /// The battle is fought out before the next round is opened, so that the round taking its place
    /// is recruited straight away and fields the champion just crowned.
    ///
    /// The moment is read again between the two, because the battle is what the guild waits on and
    /// it may well have taken the round past its next battle hour.
    async fn hold_battle_royale(&self, http: &Arc<Http>, guild_id: &str) {
        self.finish_battle_royale(http, guild_id).await;
        self.open_battle_royale(http, guild_id).await;
    }

    async fn open_battle_royale(&self, http: &Arc<Http>, guild_id: &str) {
        let battle_royale = match self
            .open_battle_royale_use_case
            .run(guild_id, &Utc::now())
            .await
        {
            Ok(Some(battle_royale)) => battle_royale,
            Ok(None) => return,
            Err(error) => {
                self.battle_royale_announcer
                    .report_error(&anyhow::Error::new(error).context(format!(
                        "Failed to open a battle royale in guild {}",
                        guild_id
                    )))
                    .await;
                return;
            }
        };

        info!(
            "Opened a battle royale in guild {}, whose battle starts at {}",
            battle_royale.guild_id(),
            battle_royale
                .starts_at()
                .with_timezone(&chrono_tz::Asia::Tokyo)
        );

        if let Some(champion) = battle_royale
            .combatants()
            .iter()
            .find(|combatant| combatant.combatant_kind().is_champion())
        {
            info!(
                "The previous champion {} is defending its title in guild {}",
                champion.character_name(),
                battle_royale.guild_id()
            );
        }

        self.battle_royale_announcer
            .announce_opening(http, &battle_royale)
            .await;
    }

    async fn finish_battle_royale(&self, http: &Arc<Http>, guild_id: &str) {
        let mut finished_battle_royale = match self
            .finish_battle_royale_use_case
            .run(guild_id, &Utc::now())
            .await
        {
            Ok(Some(finished_battle_royale)) => finished_battle_royale,
            Ok(None) => return,
            Err(failure) => {
                let context = format!(
                    "Failed to finish the battle royale in guild {}",
                    failure.battle_royale.guild_id()
                );
                self.battle_royale_announcer
                    .report_error(&anyhow::Error::new(failure.error).context(context))
                    .await;
                self.battle_royale_announcer
                    .announce_generation_failure(
                        http,
                        failure.battle_royale.announcement_channel_id(),
                    )
                    .await;
                return;
            }
        };

        // The champion is reported rather than announced, since the battle itself was fought out
        // and is still what the guild is waiting on
        if let Some(champion_storage_error) = finished_battle_royale.champion_storage_error.take() {
            self.battle_royale_announcer
                .report_error(&champion_storage_error.context(format!(
                    "Failed to keep the champion of the battle royale in guild {}",
                    guild_id
                )))
                .await;
        }

        match &finished_battle_royale.outcome {
            FinishOutcome::Fought(battle_result) => info!(
                "Fought out the battle royale in guild {}: {} combatants over {} rounds, won by {}",
                guild_id,
                battle_result.combatant_placements().len(),
                battle_result.battle_rounds().len(),
                battle_result
                    .winner()
                    .map_or("nobody", |winner| winner.character_name())
            ),
            FinishOutcome::NotEnoughCombatants { combatant_count } => info!(
                "Called off the battle royale in guild {}: only {} combatants entered",
                guild_id, combatant_count
            ),
        }

        self.battle_royale_announcer
            .announce_finish(http, &finished_battle_royale)
            .await;
    }
}

/// Frees the guild once its turn is over however it ends, so that a turn cut short by a panicking
/// task never leaves the guild skipped for good.
struct GuildBeingHeld {
    scheduler: Arc<BattleRoyaleScheduler>,
    guild_id: String,
}

impl Drop for GuildBeingHeld {
    fn drop(&mut self) {
        self.scheduler.guild_ids_being_held.remove(&self.guild_id);
    }
}
