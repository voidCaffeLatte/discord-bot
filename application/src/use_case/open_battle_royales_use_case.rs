use crate::repository::battle_royale_champion_repository::BattleRoyaleChampionRepository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use crate::repository::battle_royale_venue_repository::BattleRoyaleVenueRepository;
use chrono::{DateTime, Utc};
use domain::model::battle_royale::BattleRoyale;
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use domain::value_object::battle_royale::battle_schedule::BattleSchedule;
use domain::value_object::battle_royale::combatant::Combatant;
use std::sync::Arc;

pub struct OpenBattleRoyalesUseCase {
    battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
    battle_royale_champion_repository: Arc<dyn BattleRoyaleChampionRepository + Send + Sync>,
}

impl OpenBattleRoyalesUseCase {
    pub fn new(
        battle_royale_venue_repository: Arc<dyn BattleRoyaleVenueRepository + Send + Sync>,
        battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
        battle_royale_champion_repository: Arc<dyn BattleRoyaleChampionRepository + Send + Sync>,
    ) -> Self {
        Self {
            battle_royale_venue_repository,
            battle_royale_repository,
            battle_royale_champion_repository,
        }
    }

    /// Nothing here talks to an external service, so a venue can never fail on its own.
    pub fn run(&self, at: &DateTime<Utc>) -> Vec<BattleRoyale> {
        let starts_at = BattleSchedule::next_battle_datetime(at);

        self.battle_royale_venue_repository
            .get_all()
            .into_iter()
            .filter(|battle_royale_venue| {
                self.battle_royale_repository
                    .get_by_guild_id(battle_royale_venue.guild_id())
                    .is_err()
            })
            .map(|battle_royale_venue| {
                self.open_battle_royale(&battle_royale_venue, at, &starts_at)
            })
            .collect()
    }

    /// Opens a round and enters the guild's champion into it, so that the members have a title to
    /// take rather than an empty roster.
    ///
    /// The moment its battle is fought follows from the moment the round opens, which is what lets
    /// a round opened at any moment still be recruited towards the next battle.
    fn open_battle_royale(
        &self,
        battle_royale_venue: &BattleRoyaleVenue,
        at: &DateTime<Utc>,
        starts_at: &DateTime<Utc>,
    ) -> BattleRoyale {
        let mut battle_royale = BattleRoyale::open(
            battle_royale_venue.guild_id().to_string(),
            battle_royale_venue.announcement_channel_id().to_string(),
            *at,
            *starts_at,
        );

        // A guild that has never held a round has no champion yet, which simply leaves the roster
        // empty the way it was before
        if let Ok(battle_royale_champion) = self
            .battle_royale_champion_repository
            .get(battle_royale_venue.guild_id())
        {
            battle_royale
                .register_combatant(Combatant::new_as_champion(&battle_royale_champion, *at))
                .expect("a round that has just opened is recruiting and its roster is empty");
        }

        self.battle_royale_repository.set(battle_royale.clone());

        battle_royale
    }
}
