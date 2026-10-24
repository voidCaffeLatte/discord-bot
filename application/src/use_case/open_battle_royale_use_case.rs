use crate::repository::battle_royale_champion_repository;
use crate::repository::battle_royale_champion_repository::BattleRoyaleChampionRepository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use crate::repository::battle_royale_venue_repository;
use crate::repository::battle_royale_venue_repository::BattleRoyaleVenueRepository;
use crate::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
use chrono::{DateTime, Utc};
use domain::model::battle_royale::BattleRoyale;
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use domain::value_object::battle_royale::battle_schedule::BattleSchedule;
use domain::value_object::battle_royale::combatant::Combatant;
use std::sync::Arc;

pub struct OpenBattleRoyaleUseCase {
    battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
    battle_royale_champion_repository: Arc<dyn BattleRoyaleChampionRepository + Send + Sync>,
    battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
}

impl OpenBattleRoyaleUseCase {
    pub fn new(
        battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
        battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
        battle_royale_champion_repository: Arc<dyn BattleRoyaleChampionRepository + Send + Sync>,
        battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
    ) -> Self {
        Self {
            battle_royale_venue_repository,
            battle_royale_repository,
            battle_royale_champion_repository,
            battle_royale_guild_lock,
        }
    }

    /// Returns [`None`] when the guild has nothing to open, which is either a venue that has since
    /// been unregistered or a round that is already being recruited.
    ///
    /// Fails only when the venue or the champion cannot be read, which is told apart from one that
    /// is not there so that a guild is never silently skipped over a storage outage, nor its
    /// champion silently dropped from the round.
    pub async fn run(
        &self,
        guild_id: &str,
        at: &DateTime<Utc>,
    ) -> Result<Option<BattleRoyale>, Error> {
        // The venue is read, the round looked up and the round written under one lock, so that the
        // guild never ends up recruiting two rounds at once
        let _guild_lock_guard = self.battle_royale_guild_lock.lock(guild_id).await;

        let battle_royale_venue = match self.battle_royale_venue_repository.get(guild_id).await {
            Ok(battle_royale_venue) => battle_royale_venue,
            Err(battle_royale_venue_repository::GetError::EntryNotFound(_)) => return Ok(None),
            Err(error) => return Err(Error::StorageError(error.into())),
        };
        if self
            .battle_royale_repository
            .get_by_guild_id(guild_id)
            .is_ok()
        {
            return Ok(None);
        }

        self.open_battle_royale(&battle_royale_venue, at)
            .await
            .map(Some)
    }

    /// Opens a round and enters the guild's champion into it, so that the members have a title to
    /// take rather than an empty roster.
    ///
    /// The moment its battle is fought follows from the moment the round opens, which is what lets
    /// a round opened at any moment still be recruited towards the next battle.
    async fn open_battle_royale(
        &self,
        battle_royale_venue: &BattleRoyaleVenue,
        at: &DateTime<Utc>,
    ) -> Result<BattleRoyale, Error> {
        let mut battle_royale = BattleRoyale::open(
            battle_royale_venue.guild_id().to_string(),
            battle_royale_venue.announcement_channel_id().to_string(),
            *at,
            BattleSchedule::next_battle_datetime(at),
        );

        // A guild that has never held a round has no champion yet, which simply leaves the roster
        // empty the way it was before
        match self
            .battle_royale_champion_repository
            .get(battle_royale_venue.guild_id())
            .await
        {
            Ok(battle_royale_champion) => {
                battle_royale
                    .register_combatant(Combatant::new_as_champion(&battle_royale_champion, *at))
                    .expect("a round that has just opened is recruiting and its roster is empty");
            }
            Err(battle_royale_champion_repository::GetError::EntryNotFound(_)) => {}
            Err(error) => return Err(Error::StorageError(error.into())),
        }

        self.battle_royale_repository.set(battle_royale.clone());

        Ok(battle_royale)
    }
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("storage error")]
    StorageError(#[source] anyhow::Error),
}
