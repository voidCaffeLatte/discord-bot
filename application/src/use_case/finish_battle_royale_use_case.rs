use crate::gateway::ai_structured_text_generation_gateway::AIStructuredTextGenerationGateway;
use crate::gateway::ai_text_generation_gateway::{Message, Role};
use crate::repository::battle_royale_champion_repository;
use crate::repository::battle_royale_champion_repository::BattleRoyaleChampionRepository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use crate::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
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

pub struct FinishBattleRoyaleUseCase {
    ai_structured_text_generation_gateway:
        Arc<dyn AIStructuredTextGenerationGateway<BattleResultData> + Send + Sync>,
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
    battle_royale_champion_repository: Arc<dyn BattleRoyaleChampionRepository + Send + Sync>,
    battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
    fluent_proxy: Arc<FluentProxy>,
}

impl FinishBattleRoyaleUseCase {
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
        battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            ai_structured_text_generation_gateway,
            battle_royale_repository,
            battle_royale_champion_repository,
            battle_royale_guild_lock,
            fluent_proxy,
        }
    }

    /// Returns [`None`] when the guild has no round waiting to be fought out, which is either a
    /// guild that is not holding one, a round still recruiting towards its battle hour, a round
    /// another task is already fighting out, or a round dropped while its battle was generated.
    ///
    /// The guild is locked only while the round is claimed and while it is settled, never while
    /// the battle is generated, so that its members are told straight away that the round has
    /// closed rather than being kept waiting for minutes. The claimed round stays on the board
    /// until it is settled, which is what keeps a new round from being opened before the
    /// character that won this one is on the throne.
    pub async fn run(
        &self,
        guild_id: &str,
        at: &DateTime<Utc>,
    ) -> Result<Option<FinishedBattleRoyale>, BattleRoyaleFailure> {
        let Some(battle_royale) = self.start_fighting(guild_id, at).await else {
            return Ok(None);
        };

        let combatant_count = battle_royale.combatants().len();
        let generated_battle_result = if combatant_count < Self::MINIMUM_COMBATANT_COUNT {
            None
        } else {
            // The roster is capped as it is entered, so every combatant on it fights
            Some(
                self.generate_battle_result(battle_royale.combatants())
                    .await,
            )
        };

        let _guild_lock_guard = self.battle_royale_guild_lock.lock(guild_id).await;

        let Some(battle_royale) = self.settle(battle_royale) else {
            return Ok(None);
        };

        match generated_battle_result {
            None => Ok(Some(FinishedBattleRoyale {
                battle_royale,
                outcome: FinishOutcome::NotEnoughCombatants { combatant_count },
                champion_storage_error: None,
            })),
            Some(Ok((battle_result, winner_scar))) => {
                let champion_storage_error = self
                    .crown_champion(battle_royale.guild_id(), &battle_result, &winner_scar, at)
                    .await
                    .err();

                Ok(Some(FinishedBattleRoyale {
                    battle_royale,
                    outcome: FinishOutcome::Fought(battle_result),
                    champion_storage_error,
                }))
            }
            Some(Err(error)) => Err(BattleRoyaleFailure {
                battle_royale,
                error,
            }),
        }
    }

    async fn start_fighting(&self, guild_id: &str, at: &DateTime<Utc>) -> Option<BattleRoyale> {
        let _guild_lock_guard = self.battle_royale_guild_lock.lock(guild_id).await;

        let mut battle_royale = self
            .battle_royale_repository
            .get_by_guild_id(guild_id)
            .ok()?;
        battle_royale.start_fighting(at).ok()?;
        self.battle_royale_repository.set(battle_royale.clone());

        Some(battle_royale)
    }

    /// Takes the round off the board, or returns [`None`] when it is no longer there, which is a
    /// venue unregistered while the battle was generated and so a battle nobody is waiting for.
    ///
    /// The round is dropped whether or not the battle could be generated, so that a failure never
    /// blocks the next round from being held. Its combatants go with it, which is what makes every
    /// round start from an empty roster.
    fn settle(&self, mut battle_royale: BattleRoyale) -> Option<BattleRoyale> {
        self.battle_royale_repository.get(battle_royale.id()).ok()?;
        self.battle_royale_repository.remove(battle_royale.id());
        battle_royale.finish();

        Some(battle_royale)
    }

    /// Remembers the combatant left standing, so that the guild's next round can field it.
    ///
    /// A successful defence keeps the character and its existing scars; a new winner starts fresh.
    async fn crown_champion(
        &self,
        guild_id: &str,
        battle_result: &BattleResult,
        winner_scar: &str,
        at: &DateTime<Utc>,
    ) -> anyhow::Result<()> {
        let Some(winner) = battle_result.winner() else {
            return Ok(());
        };

        let mut battle_royale_champion =
            match BattleRoyaleChampion::crown(guild_id.to_string(), winner, *at) {
                Some(battle_royale_champion) => battle_royale_champion,
                None => match self.battle_royale_champion_repository.get(guild_id).await {
                    Ok(battle_royale_champion) => battle_royale_champion,
                    Err(battle_royale_champion_repository::GetError::EntryNotFound(_)) => {
                        return Ok(());
                    }
                    Err(error) => return Err(error.into()),
                },
            };

        battle_royale_champion.add_scar(winner_scar);
        self.battle_royale_champion_repository
            .set(battle_royale_champion)
            .await?;

        Ok(())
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

pub struct FinishedBattleRoyale {
    pub battle_royale: BattleRoyale,
    pub outcome: FinishOutcome,

    /// Set when the battle was fought out but its winner could not be kept as the champion, which
    /// still leaves the battle worth announcing to the guild that waited on it.
    pub champion_storage_error: Option<anyhow::Error>,
}

pub enum FinishOutcome {
    Fought(BattleResult),
    NotEnoughCombatants { combatant_count: usize },
}

pub struct BattleRoyaleFailure {
    pub battle_royale: BattleRoyale,
    pub error: Error,
}

/// Structured response schema handed to the AI when fighting out a battle royale.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct BattleResultData {
    /// One new lasting weakness of the winner caused by this battle, in Japanese (1–120 characters).
    /// Return an empty string if the winner already has three scars. Never repeat existing scars.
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
    #[error("failed to generate a battle result")]
    RequestError(#[source] anyhow::Error),

    #[error("no battle matched the combatants")]
    NoBattleGenerated,
}
