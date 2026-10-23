use crate::repository::battle_royale_venue_repository;
use crate::repository::battle_royale_venue_repository::BattleRoyaleVenueRepository;
use crate::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
use chrono::{DateTime, Utc};
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use std::sync::Arc;

pub struct RegisterBattleRoyaleVenueUseCase {
    battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
    battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
}

impl RegisterBattleRoyaleVenueUseCase {
    pub fn new(
        battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
        battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
    ) -> Self {
        Self {
            battle_royale_venue_repository,
            battle_royale_guild_lock,
        }
    }

    pub async fn run(
        &self,
        guild_id: &str,
        announcement_channel_id: &str,
        at: &DateTime<Utc>,
    ) -> Result<UseCaseResult, Error> {
        let _guild_lock_guard = self.battle_royale_guild_lock.lock(guild_id).await;

        let is_updated = match self.battle_royale_venue_repository.get(guild_id).await {
            Ok(_) => true,
            Err(battle_royale_venue_repository::GetError::EntryNotFound(_)) => false,
            Err(error) => return Err(Error::StorageError(error.into())),
        };

        self.battle_royale_venue_repository
            .set(BattleRoyaleVenue::new(
                guild_id.to_string(),
                announcement_channel_id.to_string(),
                *at,
            ))
            .await
            .map_err(|error| Error::StorageError(error.into()))?;

        Ok(UseCaseResult { is_updated })
    }
}

pub struct UseCaseResult {
    pub is_updated: bool,
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("storage error")]
    StorageError(#[source] anyhow::Error),
}
