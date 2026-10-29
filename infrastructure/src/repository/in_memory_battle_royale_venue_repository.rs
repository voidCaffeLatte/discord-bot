use application::repository::battle_royale_venue_repository::{
    BattleRoyaleVenueRepository, GetAllError, GetError, RemoveError, SetError,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use dashmap::DashMap;
use domain::model::battle_royale_venue::BattleRoyaleVenue;

pub struct InMemoryBattleRoyaleVenueRepository {
    battle_royale_venues: DashMap<String, BattleRoyaleVenue>,
}

impl Default for InMemoryBattleRoyaleVenueRepository {
    fn default() -> Self {
        Self {
            battle_royale_venues: DashMap::new(),
        }
    }
}

impl InMemoryBattleRoyaleVenueRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl BattleRoyaleVenueRepository for InMemoryBattleRoyaleVenueRepository {
    async fn get(&self, guild_id: &str) -> Result<BattleRoyaleVenue, GetError> {
        let guild_id = guild_id.to_string();
        self.battle_royale_venues
            .get(&guild_id)
            .map(|entry| entry.clone())
            .ok_or(GetError::EntryNotFound(guild_id))
    }

    async fn get_all(&self, _at: &DateTime<Utc>) -> Result<Vec<BattleRoyaleVenue>, GetAllError> {
        Ok(self
            .battle_royale_venues
            .iter()
            .map(|entry| entry.clone())
            .collect())
    }

    async fn set(&self, battle_royale_venue: BattleRoyaleVenue) -> Result<(), SetError> {
        self.battle_royale_venues.insert(
            battle_royale_venue.guild_id().to_string(),
            battle_royale_venue,
        );
        Ok(())
    }

    async fn remove(&self, guild_id: &str) -> Result<(), RemoveError> {
        let guild_id = guild_id.to_string();
        self.battle_royale_venues
            .remove(&guild_id)
            .map(|_| ())
            .ok_or(RemoveError::EntryNotFound(guild_id))
    }
}
