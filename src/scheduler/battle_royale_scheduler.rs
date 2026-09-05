use crate::presentation::battle_royale_announcer::BattleRoyaleAnnouncer;
use application::use_case::finish_battle_royales_use_case::{
    FinishBattleRoyalesUseCase, FinishOutcome,
};
use application::use_case::open_battle_royales_use_case::OpenBattleRoyalesUseCase;
use chrono::{DateTime, Utc};
use serenity::all::Http;
use std::sync::Arc;
use std::time::Duration;
use tracing::info;

pub struct BattleRoyaleScheduler {
    open_battle_royales_use_case: Arc<OpenBattleRoyalesUseCase>,
    finish_battle_royales_use_case: Arc<FinishBattleRoyalesUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
}

impl BattleRoyaleScheduler {
    /// How often the schedule is checked. Both the battle and the round following it are therefore
    /// held within one interval of the battle hour rather than exactly on it.
    const TICK_INTERVAL: Duration = Duration::from_secs(30);

    pub fn new(
        open_battle_royales_use_case: Arc<OpenBattleRoyalesUseCase>,
        finish_battle_royales_use_case: Arc<FinishBattleRoyalesUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    ) -> Self {
        Self {
            open_battle_royales_use_case,
            finish_battle_royales_use_case,
            battle_royale_announcer,
        }
    }

    pub async fn run(&self, http: Arc<Http>) {
        loop {
            tokio::time::sleep(Self::TICK_INTERVAL).await;

            let now = Utc::now();

            // The battle is fought out before the next round is opened, so that the round taking
            // its place is recruited straight away and fields the champion just crowned
            self.finish_battle_royales(&http, &now).await;
            self.open_battle_royales(&http, &now).await;
        }
    }

    async fn open_battle_royales(&self, http: &Arc<Http>, now: &DateTime<Utc>) {
        for battle_royale in self.open_battle_royales_use_case.run(now) {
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
    }

    async fn finish_battle_royales(&self, http: &Arc<Http>, now: &DateTime<Utc>) {
        let use_case_result = self.finish_battle_royales_use_case.run(now).await;

        for failure in use_case_result.failures {
            let Some(battle_royale) = failure.battle_royale else {
                continue;
            };

            let context = format!(
                "Failed to finish the battle royale in guild {}",
                battle_royale.guild_id()
            );
            self.battle_royale_announcer
                .report_error(&anyhow::Error::new(failure.error).context(context))
                .await;
            self.battle_royale_announcer
                .announce_generation_failure(http, battle_royale.announcement_channel_id())
                .await;
        }

        for finished_battle_royale in &use_case_result.finished_battle_royales {
            let guild_id = finished_battle_royale.battle_royale.guild_id();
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
                .announce_finish(http, finished_battle_royale)
                .await;
        }
    }
}
