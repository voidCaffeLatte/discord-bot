use crate::repository::battle_royale_venue_repository::BattleRoyaleVenueRepository;
use chrono::{DateTime, Utc};
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use std::sync::Arc;

/// Lists the guilds that hold battle royales, so that the scheduler knows which rounds it has to
/// work through.
pub struct ListBattleRoyaleVenuesUseCase {
    battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
}

impl ListBattleRoyaleVenuesUseCase {
    pub fn new(
        battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
    ) -> Self {
        Self {
            battle_royale_venue_repository,
        }
    }

    /// The venues are only a starting point: a guild whose venue is unregistered before its round
    /// is reached simply has nothing left to open or finish by the time it is.
    pub async fn run(&self, at: &DateTime<Utc>) -> Result<Vec<BattleRoyaleVenue>, Error> {
        self.battle_royale_venue_repository
            .get_all(at)
            .await
            .map_err(|error| Error::StorageError(error.into()))
    }
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("storage error")]
    StorageError(#[source] anyhow::Error),
}
