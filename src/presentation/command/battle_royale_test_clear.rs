use crate::presentation::command::{CommandFactory, CommandResult, CommandRunner};
use application::use_case::clear_battle_royale_test_combatants_use_case;
use application::use_case::clear_battle_royale_test_combatants_use_case::ClearBattleRoyaleTestCombatantsUseCase;
use async_trait::async_trait;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use fluent::fluent_args;
use serenity::all::{
    CommandInteraction, Context, CreateCommand, CreateInteractionResponseFollowup, Permissions,
};
use std::sync::Arc;

/// Removes every stand-in a round was tried out with, leaving the characters the members own.
pub struct BattleRoyaleTestClear {
    clear_battle_royale_test_combatants_use_case: Arc<ClearBattleRoyaleTestCombatantsUseCase>,
    fluent_proxy: Arc<FluentProxy>,
}

impl BattleRoyaleTestClear {
    pub fn new(
        clear_battle_royale_test_combatants_use_case: Arc<ClearBattleRoyaleTestCombatantsUseCase>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            clear_battle_royale_test_combatants_use_case,
            fluent_proxy,
        }
    }
}

#[async_trait]
impl CommandRunner for BattleRoyaleTestClear {
    async fn run(&self, context: &Context, interaction: &CommandInteraction) -> CommandResult {
        // Tidying up is not part of the game, so the guild is never told about it
        interaction.defer_ephemeral(&context.http).await?;

        let Some(guild_id) = interaction.guild_id else {
            let error_message = self
                .fluent_proxy
                .get_message("battle-royale--error--guild-only", None);
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        };

        let use_case_result = self
            .clear_battle_royale_test_combatants_use_case
            .run(&guild_id.to_string(), &Utc::now());
        let use_case_result = match use_case_result {
            Ok(use_case_result) => use_case_result,
            Err(error) => {
                let message_key = match error {
                    clear_battle_royale_test_combatants_use_case::Error::NotRecruiting => {
                        "battle-royale--error--not-recruiting"
                    }
                    clear_battle_royale_test_combatants_use_case::Error::AlreadyClosed => {
                        "battle-royale--error--already-closed"
                    }
                };
                let error_message = self.fluent_proxy.get_message(message_key, None);
                interaction
                    .create_followup(
                        &context.http,
                        CreateInteractionResponseFollowup::new().content(error_message),
                    )
                    .await?;
                return Ok(());
            }
        };

        let fluent_args = fluent_args![
            "removed-count" => use_case_result.removed_count,
            "combatant-count" => use_case_result.combatant_count,
        ];
        let response_message = self.fluent_proxy.get_message(
            "battle-royale--response--test-characters-cleared",
            Some(&fluent_args),
        );

        interaction
            .create_followup(
                &context.http,
                CreateInteractionResponseFollowup::new().content(response_message),
            )
            .await?;

        Ok(())
    }
}

pub struct Factory {
    clear_battle_royale_test_combatants_use_case: Arc<ClearBattleRoyaleTestCombatantsUseCase>,
    fluent_proxy: Arc<FluentProxy>,
}

impl Factory {
    pub fn new(
        clear_battle_royale_test_combatants_use_case: Arc<ClearBattleRoyaleTestCombatantsUseCase>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            clear_battle_royale_test_combatants_use_case,
            fluent_proxy,
        }
    }
}

impl CommandFactory for Factory {
    fn command_name(&self) -> String {
        "battle-royale-test-clear".to_string()
    }

    fn command_specification(&self) -> CreateCommand {
        CreateCommand::new(self.command_name())
            .description(
                self.fluent_proxy
                    .get_message("battle-royale--command--test-clear--description", None),
            )
            .default_member_permissions(Permissions::ADMINISTRATOR)
            .dm_permission(false)
    }

    fn create(&self) -> Box<dyn CommandRunner + Send + Sync> {
        Box::new(BattleRoyaleTestClear::new(
            self.clear_battle_royale_test_combatants_use_case.clone(),
            self.fluent_proxy.clone(),
        ))
    }
}
