use domain::model::battle_royale;
use domain::model::battle_royale::BattleRoyale;

pub trait BattleRoyaleRepository {
    fn get(&self, id: &battle_royale::Id) -> Result<BattleRoyale, Error>;

    fn get_by_guild_id(&self, guild_id: &str) -> Result<BattleRoyale, Error>;

    fn get_all(&self) -> Vec<BattleRoyale>;
    fn set(&self, battle_royale: BattleRoyale);
    fn remove(&self, id: &battle_royale::Id);
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("entry not found")]
    EntryNotFound(String),
}
