use crate::repository::battle_royale_venue_repository::BattleRoyaleVenueRepository;
use chrono::{DateTime, Utc};
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use std::sync::Arc;

pub struct RegisterBattleRoyaleVenueUseCase {
    battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
}

impl RegisterBattleRoyaleVenueUseCase {
    pub fn new(
        battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
    ) -> Self {
        Self {
            battle_royale_venue_repository,
        }
    }

    pub fn run(
        &self,
        guild_id: &str,
        announcement_channel_id: &str,
        at: &DateTime<Utc>,
    ) -> UseCaseResult {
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
