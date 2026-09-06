use application::repository::battle_royale_repository::{
    BattleRoyaleRepository, GetByGuildIdError, GetError,
};
use dashmap::DashMap;
use domain::model::battle_royale;
use domain::model::battle_royale::BattleRoyale;

pub struct InMemoryBattleRoyaleRepository {
    battle_royales: DashMap<String, BattleRoyale>,
}

impl Default for InMemoryBattleRoyaleRepository {
    fn default() -> Self {
        Self {
            battle_royales: DashMap::new(),
        }
    }
}

impl InMemoryBattleRoyaleRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl BattleRoyaleRepository for InMemoryBattleRoyaleRepository {
    fn get(&self, id: &battle_royale::Id) -> Result<BattleRoyale, GetError> {
        self.battle_royales
            .get(&id.0)
            .map(|entry| entry.clone())
            .ok_or_else(|| GetError::EntryNotFound(id.0.clone()))
    }

    fn get_by_guild_id(&self, guild_id: &str) -> Result<BattleRoyale, GetByGuildIdError> {
        self.battle_royales
            .iter()
            .find(|entry| entry.guild_id() == guild_id)
            .map(|entry| entry.clone())
            .ok_or_else(|| GetByGuildIdError::EntryNotFound(guild_id.to_string()))
    }

    fn get_all(&self) -> Vec<BattleRoyale> {
        self.battle_royales
            .iter()
            .map(|entry| entry.clone())
            .collect()
    }

    fn set(&self, battle_royale: BattleRoyale) {
        self.battle_royales
            .insert(battle_royale.id().0.clone(), battle_royale);
    }

    fn remove(&self, id: &battle_royale::Id) {
        self.battle_royales.remove(&id.0);
    }
}
