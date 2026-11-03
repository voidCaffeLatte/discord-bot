use crate::repository::battle_royale_repository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use crate::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
use chrono::{DateTime, Utc};
use domain::model::battle_royale;
use domain::value_object::user_id::UserId;
use std::sync::Arc;

pub struct LeaveBattleRoyaleUseCase {
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
    battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
}

impl LeaveBattleRoyaleUseCase {
    pub fn new(
        battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
        battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
    ) -> Self {
        Self {
            battle_royale_repository,
            battle_royale_guild_lock,
        }
    }

    pub async fn run(
        &self,
        guild_id: &str,
        participant_id: &UserId,
        at: &DateTime<Utc>,
    ) -> Result<UseCaseResult, Error> {
        let _guild_lock_guard = self.battle_royale_guild_lock.lock(guild_id).await;

        let mut battle_royale = match self.battle_royale_repository.get_by_guild_id(guild_id) {
            Ok(battle_royale) => battle_royale,
            Err(battle_royale_repository::GetByGuildIdError::EntryNotFound(_)) => {
                return Err(Error::NotRecruiting);
            }
        };

        battle_royale
            .remove_combatant(participant_id, at)
            .map_err(|error| match error {
                battle_royale::RemoveCombatantError::AlreadyClosed => Error::AlreadyClosed,
                battle_royale::RemoveCombatantError::CombatantNotFound => Error::CombatantNotFound,
            })?;

        let use_case_result = UseCaseResult {
            combatant_count: battle_royale.combatants().len(),
            announcement_channel_id: battle_royale.announcement_channel_id().to_string(),
        };
        self.battle_royale_repository.set(battle_royale);

        Ok(use_case_result)
    }
}

pub struct UseCaseResult {
    pub combatant_count: usize,
    pub announcement_channel_id: String,
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("battle royale is not recruiting")]
    NotRecruiting,

    #[error("battle royale is already closed")]
    AlreadyClosed,

    #[error("combatant is not entered")]
    CombatantNotFound,
}
