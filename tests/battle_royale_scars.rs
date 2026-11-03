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
use common::fluent_proxy::FluentProxy;
use domain::model::battle_royale::BattleRoyale;
use domain::value_object::battle_royale::combatant::Combatant;
use domain::value_object::user_id::UserId;
use fluent::{FluentResource, concurrent::FluentBundle};
use infrastructure::repository::in_memory_battle_royale_champion_repository::InMemoryBattleRoyaleChampionRepository;
use infrastructure::repository::in_memory_battle_royale_repository::InMemoryBattleRoyaleRepository;
use std::sync::{Arc, Mutex};

struct Generator {
    winner: Mutex<u32>,
    scar: Mutex<String>,
    prompts: Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl AIStructuredTextGenerationGateway<BattleResultData> for Generator {
    async fn generate_structured_text(
        &self,
        messages: &[Message],
        system: &str,
    ) -> Result<StructuredAIText<BattleResultData>, GatewayError> {
        assert!(system.contains("完全再生"));
        self.prompts.lock().unwrap().push(format!("{messages:?}"));
        let winner = *self.winner.lock().unwrap();
        Ok(StructuredAIText::new(
            BattleResultData {
                winner_scar: self.scar.lock().unwrap().clone(),
                stage_title: "舞台".into(),
                stage_description: "闘技場".into(),
                battle_rounds: vec![BattleRoundData {
                    title: "決着".into(),
                    narrative: "激闘で膝を負傷した。".into(),
                }],
                combatant_placements: (1..=2)
                    .map(|number| CombatantPlacementData {
                        participant_number: number,
                        rank: if number == winner { 1 } else { 2 },
                        epilogue: "戦いの結末".into(),
                    })
                    .collect(),
            },
            None,
        ))
    }
}

#[tokio::test]
async fn scars_survive_defences_stop_at_three_and_reset_on_a_new_champion() {
    let battles = Arc::new(InMemoryBattleRoyaleRepository::new());
    let champions = Arc::new(InMemoryBattleRoyaleChampionRepository::new());
    let generator = Arc::new(Generator {
        winner: Mutex::new(1),
        scar: Mutex::new(String::new()),
        prompts: Mutex::new(Vec::new()),
    });
    let resource =
        FluentResource::try_new(include_str!("../resource/locale/ja-JP.ftl").to_string()).unwrap();
    let mut bundle = FluentBundle::new_concurrent(vec!["ja-JP".parse().unwrap()]);
    bundle.add_resource(resource).unwrap();
    let use_case = FinishBattleRoyaleUseCase::new(
        generator.clone(),
        battles.clone(),
        champions.clone(),
        Arc::new(BattleRoyaleGuildLock::new()),
        Arc::new(FluentProxy::new(bundle)),
    );
    let now = chrono::Utc::now();
    // The rounds are fought out the way the scheduler does it, which is once their battle hour
    // has come
    let starts_at = now + chrono::Duration::hours(1);

    for round in 0..6 {
        let mut battle = BattleRoyale::open("guild".into(), "channel".into(), now, starts_at);
        let defender = match champions.get("guild").await {
            Ok(champion) => Combatant::new_as_champion(&champion, now),
            Err(_) => Combatant::new(
                UserId("first".into()),
                "owner".into(),
                "騎士".into(),
                "完全再生する騎士".into(),
                now,
            ),
        };
        battle.register_combatant(defender).unwrap();
        battle
            .register_combatant(Combatant::new(
                UserId("challenger".into()),
                "other".into(),
                "魔術師".into(),
                "炎の魔術師".into(),
                now,
            ))
            .unwrap();
        battles.set(battle);
        *generator.winner.lock().unwrap() = if round == 5 { 2 } else { 1 };
        *generator.scar.lock().unwrap() = if round == 4 {
            String::new()
        } else {
            format!("傷{round}：膝の損傷で旋回が苦手")
        };
        assert!(use_case.run("guild", &starts_at).await.is_ok());
        let champion = champions.get("guild").await.unwrap();
        if round == 5 {
            assert_eq!(champion.character_name(), "魔術師");
            assert_eq!(champion.scars(), &["傷5：膝の損傷で旋回が苦手"]);
        } else {
            assert_eq!(champion.character_profile(), "完全再生する騎士");
            assert_eq!(champion.scars().len(), (round + 1).min(3));
            assert_eq!(champion.scars()[0], "傷0：膝の損傷で旋回が苦手");
            if round > 0 {
                assert!(
                    generator
                        .prompts
                        .lock()
                        .unwrap()
                        .last()
                        .unwrap()
                        .contains("傷0：膝の損傷で旋回が苦手")
                );
            }
        }
    }

    // Missing scars invalidate a battle without changing the reigning champion.
    for count in [1, 2] {
        let before = champions.get("guild").await.unwrap();
        let mut battle = BattleRoyale::open("guild".into(), "channel".into(), now, starts_at);
        battle
            .register_combatant(Combatant::new_as_champion(&before, now))
            .unwrap();
        if count == 2 {
            battle
                .register_combatant(Combatant::new(
                    UserId("new".into()),
                    "owner".into(),
                    "新人".into(),
                    "戦士".into(),
                    now,
                ))
                .unwrap();
        }
        battles.set(battle);
        *generator.scar.lock().unwrap() = " ".into();
        let use_case_result = use_case.run("guild", &starts_at).await;
        assert_eq!(use_case_result.is_ok(), count == 1);
        assert_eq!(
            champions.get("guild").await.unwrap().scars(),
            before.scars()
        );
    }
}
