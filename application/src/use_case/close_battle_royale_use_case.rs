use crate::repository::battle_royale_repository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use chrono::{DateTime, Utc};
use domain::model::battle_royale;
use std::sync::Arc;

/// Closes the round being held ahead of its battle hour, leaving the battle itself to the next
/// scheduled finish.
pub struct CloseBattleRoyaleUseCase {
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
}

impl CloseBattleRoyaleUseCase {
    pub fn new(battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>) -> Self {
        Self {
            battle_royale_repository,
        }
    }

    pub fn run(&self, guild_id: &str, at: &DateTime<Utc>) -> Result<UseCaseResult, Error> {
        let mut battle_royale = match self.battle_royale_repository.get_by_guild_id(guild_id) {
            Ok(battle_royale) => battle_royale,
            Err(battle_royale_repository::Error::EntryNotFound(_)) => {
                return Err(Error::NotRecruiting);
            }
        };

        battle_royale.close(at).map_err(|error| match error {
            battle_royale::Error::AlreadyClosed => Error::AlreadyClosed,
            // Closing never touches the roster, so neither a missing combatant nor a full roster
            // can be reported here
            battle_royale::Error::CombatantNotFound | battle_royale::Error::RosterFull => {
                Error::NotRecruiting
            }
        })?;

        let use_case_result = UseCaseResult {
            combatant_count: battle_royale.combatants().len(),
        };
        self.battle_royale_repository.set(battle_royale);

        Ok(use_case_result)
    }
}

pub struct UseCaseResult {
    pub combatant_count: usize,
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("battle royale is not recruiting")]
    NotRecruiting,

    #[error("battle royale is already closed")]
    AlreadyClosed,
}
