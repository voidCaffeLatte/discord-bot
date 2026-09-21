use application::gateway::ai_structured_text_generation_gateway::{
    AIStructuredTextGenerationGateway, GatewayError, StructuredAIText,
};
use application::gateway::ai_text_generation_gateway::Message;
use application::repository::battle_royale_champion_repository::BattleRoyaleChampionRepository;
use application::repository::battle_royale_repository::BattleRoyaleRepository;
use application::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
use application::use_case::finish_battle_royale_use_case::{
    BattleResultData, BattleRoundData, CombatantPlacementData, FinishBattleRoyaleUseCase,
};
use application::use_case::join_battle_royale_use_case;
use application::use_case::join_battle_royale_use_case::JoinBattleRoyaleUseCase;
use chrono::{DateTime, Utc};
use common::fluent_proxy::FluentProxy;
use domain::model::battle_royale::BattleRoyale;
use domain::value_object::battle_royale::combatant::Combatant;
use fluent::{FluentResource, concurrent::FluentBundle};
use infrastructure::repository::in_memory_battle_royale_champion_repository::InMemoryBattleRoyaleChampionRepository;
use infrastructure::repository::in_memory_battle_royale_repository::InMemoryBattleRoyaleRepository;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Barrier, Notify};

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
            "first".into(),
            "owner".into(),
            "騎士".into(),
            "鎧の騎士".into(),
            *opened_at,
        ))
        .unwrap();
    battle_royale
        .register_combatant(Combatant::new(
            "second".into(),
            "other".into(),
            "魔術師".into(),
            "炎の魔術師".into(),
            *opened_at,
        ))
        .unwrap();

    battle_royale
}

#[tokio::test]
async fn a_guild_is_held_by_one_task_at_a_time() {
    let opened_at = Utc::now();
    // The rounds are fought out the way the scheduler does it, which is once their battle hour
    // has come
    let starts_at = opened_at + chrono::Duration::hours(1);
    let battle_royales = Arc::new(InMemoryBattleRoyaleRepository::new());
    let champions = Arc::new(InMemoryBattleRoyaleChampionRepository::new());
    let guild_lock = Arc::new(BattleRoyaleGuildLock::new());
    let generator = Arc::new(BlockingGenerator {
        generation_started: Notify::new(),
        generation_released: Notify::new(),
    });
    battle_royales.set(battle_royale("guild", &opened_at, &starts_at));

    let finish_use_case = Arc::new(FinishBattleRoyaleUseCase::new(
        generator.clone(),
        battle_royales.clone(),
        champions.clone(),
        guild_lock.clone(),
        fluent_proxy(),
    ));
    let join_use_case = JoinBattleRoyaleUseCase::new(battle_royales.clone(), guild_lock.clone());

    let finishing = tokio::spawn({
        let finish_use_case = finish_use_case.clone();
        async move { matches!(finish_use_case.run("guild", &starts_at).await, Ok(Some(_))) }
    });
    generator.generation_started.notified().await;

    // The battle is being generated, so the guild is held and a member entering it gets nowhere
    let joining = join_use_case.run(
        "guild",
        "late",
        "late member",
        "剣士",
        "遅れた剣士",
        &starts_at,
    );
    assert!(
        tokio::time::timeout(Duration::from_millis(50), joining)
            .await
            .is_err()
    );

    generator.generation_released.notify_one();
    assert!(finishing.await.unwrap());

    // The round was taken off the board under that same lock, so the member finds it gone rather
    // than entering a roster that has already fought
    assert!(matches!(
        join_use_case
            .run(
                "guild",
                "late",
                "late member",
                "剣士",
                "遅れた剣士",
                &starts_at
            )
            .await,
        Err(join_battle_royale_use_case::Error::NotRecruiting)
    ));
    assert_eq!(champions.get("guild").unwrap().character_name(), "騎士");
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
    assert_eq!(champions.get("guild1").unwrap().character_name(), "騎士");
    assert_eq!(champions.get("guild2").unwrap().character_name(), "騎士");
}
