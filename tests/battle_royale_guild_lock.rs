use application::gateway::ai_structured_text_generation_gateway::{
    AIStructuredTextGenerationGateway, GatewayError, StructuredAIText,
};
use application::gateway::ai_text_generation_gateway::Message;
use application::repository::battle_royale_champion_repository::BattleRoyaleChampionRepository;
use application::repository::battle_royale_repository::BattleRoyaleRepository;
use application::repository::battle_royale_venue_repository::BattleRoyaleVenueRepository;
use application::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
use application::use_case::finish_battle_royale_use_case::{
    BattleResultData, BattleRoundData, CombatantPlacementData, FinishBattleRoyaleUseCase,
    FinishedBattleRoyale,
};
use application::use_case::join_battle_royale_use_case;
use application::use_case::join_battle_royale_use_case::JoinBattleRoyaleUseCase;
use application::use_case::open_battle_royale_use_case::OpenBattleRoyaleUseCase;
use application::use_case::unregister_battle_royale_venue_use_case::UnregisterBattleRoyaleVenueUseCase;
use chrono::{DateTime, Utc};
use common::fluent_proxy::FluentProxy;
use domain::model::battle_royale::BattleRoyale;
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use domain::value_object::battle_royale::combatant::Combatant;
use domain::value_object::user_id::UserId;
use fluent::{FluentResource, concurrent::FluentBundle};
use infrastructure::repository::in_memory_battle_royale_champion_repository::InMemoryBattleRoyaleChampionRepository;
use infrastructure::repository::in_memory_battle_royale_repository::InMemoryBattleRoyaleRepository;
use infrastructure::repository::in_memory_battle_royale_venue_repository::InMemoryBattleRoyaleVenueRepository;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Barrier, Notify};
use tokio::task::JoinHandle;

/// Stops in the middle of generating a battle, which is where a round holds its guild the longest.
struct BlockingGenerator {
    generation_started: Notify,
    generation_released: Notify,
}

#[async_trait::async_trait]
impl AIStructuredTextGenerationGateway<BattleResultData> for BlockingGenerator {
    async fn generate_structured_text(
        &self,
        _messages: &[Message],
        _system: &str,
    ) -> Result<StructuredAIText<BattleResultData>, GatewayError> {
        self.generation_started.notify_one();
        self.generation_released.notified().await;

        Ok(battle_result())
    }
}

/// Answers only once every guild has reached it, so a battle is generated at all only when the
/// guilds are being fought out at the same time.
struct RendezvousGenerator {
    guilds_arrived: Barrier,
}

#[async_trait::async_trait]
impl AIStructuredTextGenerationGateway<BattleResultData> for RendezvousGenerator {
    async fn generate_structured_text(
        &self,
        _messages: &[Message],
        _system: &str,
    ) -> Result<StructuredAIText<BattleResultData>, GatewayError> {
        self.guilds_arrived.wait().await;

        Ok(battle_result())
    }
}

fn battle_result() -> StructuredAIText<BattleResultData> {
    StructuredAIText::new(
        BattleResultData {
            winner_scar: "右腕の火傷で剣を振り抜けない".into(),
            stage_title: "舞台".into(),
            stage_description: "闘技場".into(),
            battle_rounds: vec![BattleRoundData {
                title: "決着".into(),
                narrative: "激闘の末に決着した。".into(),
            }],
            combatant_placements: vec![
                CombatantPlacementData {
                    participant_number: 1,
                    rank: 1,
                    epilogue: "勝利".into(),
                },
                CombatantPlacementData {
                    participant_number: 2,
                    rank: 2,
                    epilogue: "敗北".into(),
                },
            ],
        },
        None,
    )
}

fn fluent_proxy() -> Arc<FluentProxy> {
    let resource =
        FluentResource::try_new(include_str!("../resource/locale/ja-JP.ftl").to_string()).unwrap();
    let mut bundle = FluentBundle::new_concurrent(vec!["ja-JP".parse().unwrap()]);
    bundle.add_resource(resource).unwrap();

    Arc::new(FluentProxy::new(bundle))
}

fn battle_royale(
    guild_id: &str,
    opened_at: &DateTime<Utc>,
    starts_at: &DateTime<Utc>,
) -> BattleRoyale {
    let mut battle_royale = BattleRoyale::open(
        guild_id.to_string(),
        "channel".to_string(),
        *opened_at,
        *starts_at,
    );
    battle_royale
        .register_combatant(Combatant::new(
            UserId("first".into()),
            "owner".into(),
            "騎士".into(),
            "鎧の騎士".into(),
            *opened_at,
        ))
        .unwrap();
    battle_royale
        .register_combatant(Combatant::new(
            UserId("second".into()),
            "other".into(),
            "魔術師".into(),
            "炎の魔術師".into(),
            *opened_at,
        ))
        .unwrap();

    battle_royale
}

/// Long enough for a use case that only touches memory, far too short for one waiting on a battle.
const PROMPT_ANSWER_TIMEOUT: Duration = Duration::from_millis(50);

struct Fixture {
    starts_at: DateTime<Utc>,
    battle_royales: Arc<InMemoryBattleRoyaleRepository>,
    battle_royale_venues: Arc<InMemoryBattleRoyaleVenueRepository>,
    champions: Arc<InMemoryBattleRoyaleChampionRepository>,
    guild_lock: Arc<BattleRoyaleGuildLock>,
    generator: Arc<BlockingGenerator>,
    finish_use_case: Arc<FinishBattleRoyaleUseCase>,
}

impl Fixture {
    async fn new() -> Self {
        let opened_at = Utc::now();
        // The rounds are fought out the way the scheduler does it, which is once their battle
        // hour has come
        let starts_at = opened_at + chrono::Duration::hours(1);
        let battle_royales = Arc::new(InMemoryBattleRoyaleRepository::new());
        let battle_royale_venues = Arc::new(InMemoryBattleRoyaleVenueRepository::new());
        let champions = Arc::new(InMemoryBattleRoyaleChampionRepository::new());
        let guild_lock = Arc::new(BattleRoyaleGuildLock::new());
        let generator = Arc::new(BlockingGenerator {
            generation_started: Notify::new(),
            generation_released: Notify::new(),
        });
        battle_royale_venues
            .set(BattleRoyaleVenue::new(
                "guild".to_string(),
                "channel".to_string(),
                opened_at,
            ))
            .await
            .unwrap();
        battle_royales.set(battle_royale("guild", &opened_at, &starts_at));

        let finish_use_case = Arc::new(FinishBattleRoyaleUseCase::new(
            generator.clone(),
            battle_royales.clone(),
            champions.clone(),
            guild_lock.clone(),
            fluent_proxy(),
        ));

        Self {
            starts_at,
            battle_royales,
            battle_royale_venues,
            champions,
            guild_lock,
            generator,
            finish_use_case,
        }
    }

    /// Starts fighting the guild's round out and returns once its battle is being generated.
    async fn start_finishing(&self) -> JoinHandle<Result<Option<FinishedBattleRoyale>, ()>> {
        let finishing = tokio::spawn({
            let finish_use_case = self.finish_use_case.clone();
            let starts_at = self.starts_at;
            async move {
                finish_use_case
                    .run("guild", &starts_at)
                    .await
                    .map_err(|_| ())
            }
        });
        self.generator.generation_started.notified().await;

        finishing
    }
}

#[tokio::test]
async fn a_round_being_fought_turns_everyone_else_away_without_waiting() {
    let fixture = Fixture::new().await;
    let join_use_case =
        JoinBattleRoyaleUseCase::new(fixture.battle_royales.clone(), fixture.guild_lock.clone());
    let open_use_case = OpenBattleRoyaleUseCase::new(
        fixture.battle_royale_venues.clone(),
        fixture.battle_royales.clone(),
        fixture.champions.clone(),
        fixture.guild_lock.clone(),
    );

    let finishing = fixture.start_finishing().await;

    let late_participant_id = UserId("late".into());
    let joining = join_use_case.run(
        "guild",
        &late_participant_id,
        "late member",
        "剣士",
        "遅れた剣士",
        &fixture.starts_at,
    );
    assert!(matches!(
        tokio::time::timeout(PROMPT_ANSWER_TIMEOUT, joining)
            .await
            .expect("a member must not wait on the battle being generated"),
        Err(join_battle_royale_use_case::Error::AlreadyClosed)
    ));

    // The round is claimed by the task generating it, so it is never fought out twice
    let finishing_again = fixture.finish_use_case.run("guild", &fixture.starts_at);
    assert!(matches!(
        tokio::time::timeout(PROMPT_ANSWER_TIMEOUT, finishing_again)
            .await
            .expect("a second finish must not wait on the battle being generated"),
        Ok(None)
    ));

    // The round stays on the board until it is settled, so no round is opened before the
    // champion it produces is crowned
    let opening = open_use_case.run("guild", &fixture.starts_at);
    assert!(matches!(
        tokio::time::timeout(PROMPT_ANSWER_TIMEOUT, opening)
            .await
            .expect("opening must not wait on the battle being generated"),
        Ok(None)
    ));

    fixture.generator.generation_released.notify_one();
    assert!(matches!(finishing.await.unwrap(), Ok(Some(_))));

    assert!(fixture.battle_royales.get_by_guild_id("guild").is_err());
    assert_eq!(
        fixture
            .champions
            .get("guild")
            .await
            .unwrap()
            .character_name(),
        "騎士"
    );
}

#[tokio::test]
async fn a_battle_generated_for_an_unregistered_venue_is_discarded() {
    let fixture = Fixture::new().await;
    let unregister_use_case = UnregisterBattleRoyaleVenueUseCase::new(
        fixture.battle_royale_venues.clone(),
        fixture.battle_royales.clone(),
        fixture.champions.clone(),
        fixture.guild_lock.clone(),
    );

    let finishing = fixture.start_finishing().await;

    let unregistering = unregister_use_case.run("guild");
    assert!(
        tokio::time::timeout(PROMPT_ANSWER_TIMEOUT, unregistering)
            .await
            .expect("unregistering must not wait on the battle being generated")
            .is_ok()
    );

    fixture.generator.generation_released.notify_one();

    // Nothing is announced to the channel the guild has stopped using, and no champion walks back
    // onto a throne the guild has cleared
    assert!(matches!(finishing.await.unwrap(), Ok(None)));
    assert!(fixture.champions.get("guild").await.is_err());
}

#[tokio::test]
async fn guilds_are_held_independently_of_one_another() {
    let opened_at = Utc::now();
    let starts_at = opened_at + chrono::Duration::hours(1);
    let battle_royales = Arc::new(InMemoryBattleRoyaleRepository::new());
    let champions = Arc::new(InMemoryBattleRoyaleChampionRepository::new());
    let generator = Arc::new(RendezvousGenerator {
        guilds_arrived: Barrier::new(2),
    });
    battle_royales.set(battle_royale("guild1", &opened_at, &starts_at));
    battle_royales.set(battle_royale("guild2", &opened_at, &starts_at));

    let finish_use_case = Arc::new(FinishBattleRoyaleUseCase::new(
        generator.clone(),
        battle_royales.clone(),
        champions.clone(),
        Arc::new(BattleRoyaleGuildLock::new()),
        fluent_proxy(),
    ));

    let finishings = ["guild1", "guild2"].map(|guild_id| {
        let finish_use_case = finish_use_case.clone();
        tokio::spawn(async move {
            matches!(finish_use_case.run(guild_id, &starts_at).await, Ok(Some(_)))
        })
    });

    for finishing in finishings {
        assert!(
            tokio::time::timeout(Duration::from_secs(5), finishing)
                .await
                .expect("both guilds have to be fought out at the same time")
                .unwrap()
        );
    }
    assert_eq!(
        champions.get("guild1").await.unwrap().character_name(),
        "騎士"
    );
    assert_eq!(
        champions.get("guild2").await.unwrap().character_name(),
        "騎士"
    );
}
