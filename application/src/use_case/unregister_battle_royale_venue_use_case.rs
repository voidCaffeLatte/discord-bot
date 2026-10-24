use crate::repository::battle_royale_champion_repository;
use crate::repository::battle_royale_champion_repository::BattleRoyaleChampionRepository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use crate::repository::battle_royale_venue_repository;
use crate::repository::battle_royale_venue_repository::BattleRoyaleVenueRepository;
use crate::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
use std::sync::Arc;

pub struct UnregisterBattleRoyaleVenueUseCase {
    battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
    battle_royale_champion_repository: Arc<dyn BattleRoyaleChampionRepository + Send + Sync>,
    battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
}

impl UnregisterBattleRoyaleVenueUseCase {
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

    pub async fn run(&self, guild_id: &str) -> Result<UseCaseResult, Error> {
        let _guild_lock_guard = self.battle_royale_guild_lock.lock(guild_id).await;

        // Read the venue before removing it, so that the guild can still be told where the battle
        // royale used to be announced
        let battle_royale_venue = self
            .battle_royale_venue_repository
            .get(guild_id)
            .await
            .map_err(|error| match error {
                battle_royale_venue_repository::GetError::EntryNotFound(_) => Error::VenueNotFound,
                error => Error::StorageError(error.into()),
            })?;

        // Drop the champion before the venue, so that a guild registering again months later
        // starts over instead of having a character it has long forgotten walk back onto the
        // throne, and so that a failure here leaves the venue in place to be unregistered again
        match self
            .battle_royale_champion_repository
            .remove(guild_id)
            .await
        {
            Ok(()) | Err(battle_royale_champion_repository::RemoveError::EntryNotFound(_)) => {}
            Err(error) => return Err(Error::StorageError(error.into())),
        }

        self.battle_royale_venue_repository
            .remove(guild_id)
            .await
            .map_err(|error| match error {
                battle_royale_venue_repository::RemoveError::EntryNotFound(_) => {
                    Error::VenueNotFound
                }
                error => Error::StorageError(error.into()),
            })?;

        // Drop the round being held, and the combatants entered into it, so that it is never
        // announced to an unregistered channel
        if let Ok(battle_royale) = self.battle_royale_repository.get_by_guild_id(guild_id) {
            self.battle_royale_repository.remove(battle_royale.id());
        }

        Ok(UseCaseResult {
            announcement_channel_id: battle_royale_venue.announcement_channel_id().to_string(),
        })
    }
}

pub struct UseCaseResult {
    pub announcement_channel_id: String,
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("battle royale venue is not found")]
    VenueNotFound,

    #[error("storage error")]
    StorageError(#[source] anyhow::Error),
}
