use async_trait::async_trait;
use domain::model::battle_royale_champion::BattleRoyaleChampion;

#[async_trait]
pub trait BattleRoyaleChampionRepository {
    async fn get(&self, guild_id: &str) -> Result<BattleRoyaleChampion, GetError>;
    async fn set(&self, battle_royale_champion: BattleRoyaleChampion) -> Result<(), SetError>;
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
