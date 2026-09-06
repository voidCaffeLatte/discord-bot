use crate::presentation::battle_royale_announcer::BattleRoyaleAnnouncer;
use crate::presentation::command::CommandResult;
use crate::presentation::command::battle_royale;
use application::use_case::unregister_battle_royale_venue_use_case;
use application::use_case::unregister_battle_royale_venue_use_case::UnregisterBattleRoyaleVenueUseCase;
use common::fluent_proxy::FluentProxy;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommandOption,
    CreateInteractionResponseFollowup,
};
use tracing::info;

pub fn sub_command_specification(fluent_proxy: &FluentProxy) -> CreateCommandOption {
    CreateCommandOption::new(
        CommandOptionType::SubCommand,
        "unregister",
        fluent_proxy.get_message(
            "battle-royale--command--admin-unregister--description",
            None,
        ),
    )
}

pub async fn run(
    unregister_battle_royale_venue_use_case: &UnregisterBattleRoyaleVenueUseCase,
    battle_royale_announcer: &BattleRoyaleAnnouncer,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
) -> CommandResult {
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

    let use_case_result = unregister_battle_royale_venue_use_case.run(&guild_id.to_string());
    let use_case_result = match use_case_result {
        Ok(use_case_result) => use_case_result,
        Err(unregister_battle_royale_venue_use_case::Error::VenueNotFound) => {
            let error_message =
                fluent_proxy.get_message("battle-royale--error--venue-not-registered", None);
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        }
    };

    info!("Unregistered guild {} as a battle royale venue", guild_id);

    let response_message =
        fluent_proxy.get_message("battle-royale--response--venue-unregistered", None);
    interaction
        .create_followup(
            &context.http,
            CreateInteractionResponseFollowup::new().content(response_message),
        )
        .await?;

    // The channel it used to announce to is told last, so that the members watching it learn
    // the battle royale has ended there
    battle_royale_announcer
        .announce_venue_unregistered(&context.http, &use_case_result.announcement_channel_id)
        .await;

    Ok(())
}
