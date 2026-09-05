use crate::gateway::ai_structured_text_generation_gateway::AIStructuredTextGenerationGateway;
use crate::gateway::ai_text_generation_gateway::{Message, Role};
use crate::repository::battle_royale_champion_repository::BattleRoyaleChampionRepository;
use crate::repository::battle_royale_repository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use chrono::{DateTime, Utc};
use common::fluent_proxy::FluentProxy;
use domain::model::battle_royale::BattleRoyale;
use domain::model::battle_royale_champion::BattleRoyaleChampion;
use domain::value_object::battle_royale::battle_result::BattleResult;
use domain::value_object::battle_royale::battle_round::BattleRound;
use domain::value_object::battle_royale::battle_stage::BattleStage;
use domain::value_object::battle_royale::combatant::Combatant;
use domain::value_object::battle_royale::combatant_placement::CombatantPlacement;
use fluent::fluent_args;
use std::sync::Arc;

pub struct FinishBattleRoyalesUseCase {
    ai_structured_text_generation_gateway:
        Arc<dyn AIStructuredTextGenerationGateway<BattleResultData> + Send + Sync>,
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
    battle_royale_champion_repository: Arc<dyn BattleRoyaleChampionRepository + Send + Sync>,
    fluent_proxy: Arc<FluentProxy>,
}

impl FinishBattleRoyalesUseCase {
    /// A battle royale needs opponents, so a lone combatant is not enough to hold one.
    pub const MINIMUM_COMBATANT_COUNT: usize = 2;

    /// A battle runs for as many rounds as it has combatants, plus this much room for the clashes
    /// that take more than one round to settle, so that a fuller roster is fought out at greater
    /// length rather than over the same handful of rounds.
    const ADDITIONAL_BATTLE_ROUND_COUNT: usize = 2;

    pub fn new(
        ai_structured_text_generation_gateway: Arc<
            dyn AIStructuredTextGenerationGateway<BattleResultData> + Send + Sync,
        >,
        battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
        battle_royale_champion_repository: Arc<dyn BattleRoyaleChampionRepository + Send + Sync>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            ai_structured_text_generation_gateway,
            battle_royale_repository,
            battle_royale_champion_repository,
            fluent_proxy,
        }
    }

    /// A round that fails is reported through [`UseCaseResult::failures`] so that a single failing
    /// guild never prevents the other guilds from seeing their battle.
    pub async fn run(&self, at: &DateTime<Utc>) -> UseCaseResult {
        let mut finished_battle_royales = Vec::new();
        let mut failures = Vec::new();

        for battle_royale in self.battle_royale_repository.get_all() {
            if !battle_royale.is_closed(at) {
                continue;
            }

            match self.finish_battle_royale(battle_royale, at).await {
                Ok(finished_battle_royale) => finished_battle_royales.push(finished_battle_royale),
                Err(failure) => failures.push(failure),
            }
        }

        UseCaseResult {
            finished_battle_royales,
            failures,
        }
    }

    pub async fn run_for_guild(
        &self,
        guild_id: &str,
        at: &DateTime<Utc>,
    ) -> Result<FinishedBattleRoyale, BattleRoyaleFailure> {
        let battle_royale = match self.battle_royale_repository.get_by_guild_id(guild_id) {
            Ok(battle_royale) => battle_royale,
            Err(battle_royale_repository::Error::EntryNotFound(_)) => {
                return Err(BattleRoyaleFailure {
                    battle_royale: None,
                    error: Error::BattleRoyaleNotFound,
                });
            }
        };

        self.finish_battle_royale(battle_royale, at).await
    }

    async fn finish_battle_royale(
        &self,
        mut battle_royale: BattleRoyale,
        at: &DateTime<Utc>,
    ) -> Result<FinishedBattleRoyale, BattleRoyaleFailure> {
        // The round is dropped whether or not the battle could be generated, so that a failure
        // never blocks the next round from being held. Its combatants go with it, which is what
        // makes every round start from an empty roster.
        battle_royale.finish();
        self.battle_royale_repository.remove(battle_royale.id());

        if battle_royale.combatants().len() < Self::MINIMUM_COMBATANT_COUNT {
            let combatant_count = battle_royale.combatants().len();
            return Ok(FinishedBattleRoyale {
                battle_royale,
                outcome: FinishOutcome::NotEnoughCombatants { combatant_count },
            });
        }

        // The roster is capped as it is entered, so every combatant on it fights
        let combatants = battle_royale.combatants().to_vec();

        match self.generate_battle_result(&combatants).await {
            Ok((battle_result, winner_scar)) => {
                self.crown_champion(battle_royale.guild_id(), &battle_result, &winner_scar, at);

                Ok(FinishedBattleRoyale {
                    battle_royale,
                    outcome: FinishOutcome::Fought(battle_result),
                })
            }
            Err(error) => Err(BattleRoyaleFailure {
                battle_royale: Some(battle_royale),
                error,
            }),
        }
    }

    /// Remembers the combatant left standing, so that the guild's next round can field it.
    ///
    /// A successful defence keeps the character and its existing scars; a new winner starts fresh.
    fn crown_champion(
        &self,
        guild_id: &str,
        battle_result: &BattleResult,
        winner_scar: &str,
        at: &DateTime<Utc>,
    ) {
        let Some(mut battle_royale_champion) = battle_result.winner().and_then(|winner| {
            BattleRoyaleChampion::crown(guild_id.to_string(), winner, *at)
                .or_else(|| self.battle_royale_champion_repository.get(guild_id).ok())
        }) else {
            return;
        };

        battle_royale_champion.add_scar(winner_scar);
        self.battle_royale_champion_repository
            .set(battle_royale_champion);
    }

    async fn generate_battle_result(
        &self,
        combatants: &[Combatant],
    ) -> Result<(BattleResult, String), Error> {
        // Every round becomes a message of its own, so the count is asked for outright rather
        // than left to the AI, and bounded again below in case the answer ignored it
        let battle_round_count = combatants.len() + Self::ADDITIONAL_BATTLE_ROUND_COUNT;

        let fluent_args = fluent_args![
            "battle-round-count" => battle_round_count,
        ];
        let system_prompt = self
            .fluent_proxy
            .get_message("battle-royale--battle--system-prompt", Some(&fluent_args));

        // The AI echoes back the participant number instead of the participant ID, so that a
        // hallucinated identifier can never be mistaken for a real participant
        let combatants_message = combatants
            .iter()
            .enumerate()
            .map(|(index, combatant)| {
                let fluent_args = fluent_args![
                    "participant-number" => index + 1,
                    "combatant-name" => combatant.character_name(),
                    "character-profile" => combatant.character_profile(),
                    "scars" => combatant.scars().join("\n"),
                ];
                self.fluent_proxy
                    .get_message("battle-royale--battle--combatant", Some(&fluent_args))
            })
            .collect::<Vec<_>>()
            .join("\n");

        let fluent_args = fluent_args![
            "combatant-count" => combatants.len(),
            "combatants" => combatants_message,
        ];
        let user_prompt = self
            .fluent_proxy
            .get_message("battle-royale--battle--user-prompt", Some(&fluent_args));
        let messages = [Message::new(Role::User, user_prompt.to_string())];

        let structured_ai_text = self
            .ai_structured_text_generation_gateway
            .generate_structured_text(&messages, &system_prompt)
            .await
            .map_err(|error| Error::RequestError(error.into()))?;
        let (battle_result_data, _) = structured_ai_text.into_parts();

        // Do not persist a scar for an ambiguous or incomplete winner selection.
        let mut numbers = battle_result_data
            .combatant_placements
            .iter()
            .map(|placement| placement.participant_number)
            .collect::<Vec<_>>();
        let mut ranks = battle_result_data
            .combatant_placements
            .iter()
            .map(|placement| placement.rank)
            .collect::<Vec<_>>();
        numbers.sort_unstable();
        ranks.sort_unstable();
        let expected = (1..=combatants.len() as u32).collect::<Vec<_>>();
        if numbers != expected || ranks != expected {
            return Err(Error::NoBattleGenerated);
        }
        let winner_number = battle_result_data
            .combatant_placements
            .iter()
            .find(|placement| placement.rank == 1)
            .unwrap()
            .participant_number;
        let winner = &combatants[winner_number as usize - 1];
        let winner_scar = battle_result_data.winner_scar.trim().to_string();
        if winner.scars().len() < BattleRoyaleChampion::MAXIMUM_SCAR_COUNT
            && (winner_scar.is_empty()
                || winner_scar.chars().count() > BattleRoyaleChampion::MAXIMUM_SCAR_LENGTH)
        {
            return Err(Error::NoBattleGenerated);
        }

        // Keep the roster order rather than the order the AI answered in
        let combatant_placements = combatants
            .iter()
            .enumerate()
            .filter_map(|(index, combatant)| {
                let participant_number = (index + 1) as u32;
                let combatant_placement_data = battle_result_data
                    .combatant_placements
                    .iter()
                    .find(|data| data.participant_number == participant_number)?;

                Some(CombatantPlacement::from_combatant(
                    combatant,
                    combatant_placement_data.rank,
                    combatant_placement_data.epilogue.clone(),
                ))
            })
            .collect::<Vec<_>>();

        if combatant_placements.is_empty() {
            return Err(Error::NoBattleGenerated);
        }

        let battle_rounds = battle_result_data
            .battle_rounds
            .into_iter()
            .take(battle_round_count)
            .map(|battle_round_data| {
                BattleRound::new(battle_round_data.title, battle_round_data.narrative)
            })
            .collect::<Vec<_>>();

        if battle_rounds.is_empty() {
            return Err(Error::NoBattleGenerated);
        }

        Ok((
            BattleResult::new(
                BattleStage::new(
                    battle_result_data.stage_title,
                    battle_result_data.stage_description,
                ),
                battle_rounds,
                combatant_placements,
            ),
            winner_scar,
        ))
    }
}

pub struct UseCaseResult {
    pub finished_battle_royales: Vec<FinishedBattleRoyale>,
    pub failures: Vec<BattleRoyaleFailure>,
}

pub struct FinishedBattleRoyale {
    pub battle_royale: BattleRoyale,
    pub outcome: FinishOutcome,
}

pub enum FinishOutcome {
    Fought(BattleResult),
    NotEnoughCombatants { combatant_count: usize },
}

pub struct BattleRoyaleFailure {
    /// Absent when the round could not even be found, so that there is no channel to apologise to.
    pub battle_royale: Option<BattleRoyale>,
    pub error: Error,
}

/// Structured response schema handed to the AI when fighting out a battle royale.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct BattleResultData {
    /// One new lasting weakness of the winner caused by this battle, in Japanese (1–120 characters).
    /// Return an empty string if the winner already has five scars. Never repeat existing scars.
    pub winner_scar: String,

    /// A short name of the place the battle is fought in.
    pub stage_title: String,

    /// A vivid description of that place and the rules the combatants are bound by.
    pub stage_description: String,

    /// The battle told in order, from the opening clash to the moment the winner is left standing.
    pub battle_rounds: Vec<BattleRoundData>,

    /// One entry per combatant, covering every participant number given in the prompt.
    pub combatant_placements: Vec<CombatantPlacementData>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct BattleRoundData {
    /// A short title of this scene of the battle.
    pub title: String,

    /// What happened in this scene, and to which combatants.
    pub narrative: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct CombatantPlacementData {
    /// The participant number given in the prompt.
    pub participant_number: u32,

    /// The final placement, where 1 is the last combatant standing.
    pub rank: u32,

    /// How this combatant's battle ended.
    pub epilogue: String,
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("battle royale is not being held")]
    BattleRoyaleNotFound,

    #[error("failed to generate a battle result")]
    RequestError(#[source] anyhow::Error),

    #[error("no battle matched the combatants")]
    NoBattleGenerated,
}
