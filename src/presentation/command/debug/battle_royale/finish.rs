use crate::presentation::command::CommandResult;
use application::use_case::close_battle_royale_use_case;
use application::use_case::close_battle_royale_use_case::CloseBattleRoyaleUseCase;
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
        "finish",
        fluent_proxy.get_message("debug--command--battle-royale-finish--description", None),
    )
}

/// Closes the round being held without waiting for its battle hour, so that the scheduler fights
/// it out on its next round of work.
pub async fn run(
    close_battle_royale_use_case: &CloseBattleRoyaleUseCase,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
) -> CommandResult {
    // The battle is posted by the scheduler, so only the administrator who asked for it is
    // answered here
    interaction.defer_ephemeral(&context.http).await?;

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

    let use_case_result = close_battle_royale_use_case
        .run(&guild_id.to_string(), &Utc::now())
        .await;
    let use_case_result = match use_case_result {
        Ok(use_case_result) => use_case_result,
        Err(error) => {
            let message_key = match error {
                close_battle_royale_use_case::Error::NotRecruiting => {
                    "battle-royale--error--not-recruiting"
                }
                close_battle_royale_use_case::Error::AlreadyClosed => {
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
        "combatant-count" => use_case_result.combatant_count,
    ];
    let response_message = fluent_proxy.get_message(
        "battle-royale--response--finish-scheduled",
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
