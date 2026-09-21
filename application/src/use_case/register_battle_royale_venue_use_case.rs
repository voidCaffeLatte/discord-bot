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
    ) -> UseCaseResult {
        let _guild_lock_guard = self.battle_royale_guild_lock.lock(guild_id).await;

        let is_updated = self.battle_royale_venue_repository.get(guild_id).is_ok();

        self.battle_royale_venue_repository
            .set(BattleRoyaleVenue::new(
                guild_id.to_string(),
                announcement_channel_id.to_string(),
                *at,
            ));

        UseCaseResult { is_updated }
    }
}

pub struct UseCaseResult {
    pub is_updated: bool,
}
