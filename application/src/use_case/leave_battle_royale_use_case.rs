use crate::repository::battle_royale_repository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use chrono::{DateTime, Utc};
use domain::model::battle_royale;
use std::sync::Arc;

pub struct LeaveBattleRoyaleUseCase {
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
}

impl LeaveBattleRoyaleUseCase {
    pub fn new(battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>) -> Self {
        Self {
            battle_royale_repository,
        }
    }

    pub fn run(
        &self,
        guild_id: &str,
        participant_id: &str,
        at: &DateTime<Utc>,
    ) -> Result<UseCaseResult, Error> {
        let mut battle_royale = match self.battle_royale_repository.get_by_guild_id(guild_id) {
            Ok(battle_royale) => battle_royale,
            Err(battle_royale_repository::Error::EntryNotFound(_)) => {
                return Err(Error::NotRecruiting);
            }
        };

        battle_royale
            .remove_combatant(participant_id, at)
            .map_err(|error| match error {
                battle_royale::Error::AlreadyClosed => Error::AlreadyClosed,
                battle_royale::Error::CombatantNotFound => Error::CombatantNotFound,
                // Leaving only ever frees a slot, so a full roster cannot be reported here
                battle_royale::Error::RosterFull => Error::NotRecruiting,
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
