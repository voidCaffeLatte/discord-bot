use crate::presentation::command::CommandResult;
use crate::presentation::command::battle_royale;
use application::use_case::clear_battle_royale_test_combatants_use_case;
use application::use_case::clear_battle_royale_test_combatants_use_case::ClearBattleRoyaleTestCombatantsUseCase;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use fluent::fluent_args;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommandOption,
    CreateInteractionResponseFollowup,
};

pub fn sub_command_specification(fluent_proxy: &FluentProxy) -> CreateCommandOption {
    CreateCommandOption::new(
        CommandOptionType::SubCommand,
        "clear",
        fluent_proxy.get_message("battle-royale--command--debug-clear--description", None),
    )
}

/// Removes every stand-in a round was tried out with, leaving the characters the members own.
pub async fn run(
    clear_battle_royale_test_combatants_use_case: &ClearBattleRoyaleTestCombatantsUseCase,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
) -> CommandResult {
    // Tidying up is not part of the game, so the guild is never told about it
    interaction.defer_ephemeral(&context.http).await?;

    if !battle_royale::ensure_administrator(fluent_proxy, context, interaction).await? {
        return Ok(());
    }

    let Some(guild_id) = interaction.guild_id else {
        let error_message = fluent_proxy.get_message("battle-royale--error--guild-only", None);
        interaction
            .create_followup(
                &context.http,
                CreateInteractionResponseFollowup::new().content(error_message),
            )
            .await?;
        return Ok(());
    };

    let use_case_result =
        clear_battle_royale_test_combatants_use_case.run(&guild_id.to_string(), &Utc::now());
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
            let error_message = fluent_proxy.get_message(message_key, None);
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
    let response_message = fluent_proxy.get_message(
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
