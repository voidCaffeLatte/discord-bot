use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::model::battle_royale_venue::BattleRoyaleVenue;

#[async_trait]
pub trait BattleRoyaleVenueRepository {
    async fn get(&self, guild_id: &str) -> Result<BattleRoyaleVenue, GetError>;
    async fn get_all(&self, at: &DateTime<Utc>) -> Result<Vec<BattleRoyaleVenue>, GetAllError>;
    async fn set(&self, battle_royale_venue: BattleRoyaleVenue) -> Result<(), SetError>;
    async fn remove(&self, guild_id: &str) -> Result<(), RemoveError>;
}

#[derive(thiserror::Error, Debug)]
pub enum GetError {
    #[error("entry not found")]
    EntryNotFound(String),

    #[error("unexpected storage failure")]
    Unexpected(#[source] anyhow::Error),
}

#[derive(thiserror::Error, Debug)]
pub enum GetAllError {
    #[error("unexpected storage failure")]
    Unexpected(#[source] anyhow::Error),
}

#[derive(thiserror::Error, Debug)]
pub enum SetError {
    #[error("unexpected storage failure")]
    Unexpected(#[source] anyhow::Error),
}

#[derive(thiserror::Error, Debug)]
pub enum RemoveError {
    #[error("entry not found")]
    EntryNotFound(String),

    #[error("unexpected storage failure")]
    Unexpected(#[source] anyhow::Error),
}
