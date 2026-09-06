use crate::presentation::battle_royale_announcer::BattleRoyaleAnnouncer;
use crate::presentation::command::CommandResult;
use crate::presentation::command::battle_royale;
use application::use_case::finish_battle_royales_use_case::FinishBattleRoyalesUseCase;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommandOption,
    CreateInteractionResponseFollowup,
};

pub fn sub_command_specification(fluent_proxy: &FluentProxy) -> CreateCommandOption {
    CreateCommandOption::new(
        CommandOptionType::SubCommand,
        "finish",
        fluent_proxy.get_message("battle-royale--command--debug-finish--description", None),
    )
}

/// Closes the round being held and posts its battle without waiting for the battle to start.
pub async fn run(
    finish_battle_royales_use_case: &FinishBattleRoyalesUseCase,
    battle_royale_announcer: &BattleRoyaleAnnouncer,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
) -> CommandResult {
    // Generating the battle and posting it round by round takes a while, which the deferred
    // reply covers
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

    let finished_battle_royale = finish_battle_royales_use_case
        .run_for_guild(&guild_id.to_string(), &Utc::now())
        .await;
    let finished_battle_royale = match finished_battle_royale {
        Ok(finished_battle_royale) => finished_battle_royale,
        Err(failure) => {
            // Without a round there is no channel to apologise to, so only a generation
            // failure is announced publicly
            let Some(battle_royale) = failure.battle_royale else {
                let error_message =
                    fluent_proxy.get_message("battle-royale--error--not-held", None);
                interaction
                    .create_followup(
                        &context.http,
                        CreateInteractionResponseFollowup::new().content(error_message),
                    )
                    .await?;
                return Ok(());
            };

            let context_message = format!(
                "Failed to finish the battle royale in guild {}",
                battle_royale.guild_id()
            );
            battle_royale_announcer
                .report_error(&anyhow::Error::new(failure.error).context(context_message))
                .await;
            battle_royale_announcer
                .announce_generation_failure(&context.http, battle_royale.announcement_channel_id())
                .await;

            let error_message =
                fluent_proxy.get_message("battle-royale--result--generation-failed", None);
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        }
    };

    battle_royale_announcer
        .announce_finish(&context.http, &finished_battle_royale)
        .await;

    let response_message = fluent_proxy.get_message("battle-royale--response--finished", None);
    interaction
        .create_followup(
            &context.http,
            CreateInteractionResponseFollowup::new().content(response_message),
        )
        .await?;

    Ok(())
}
