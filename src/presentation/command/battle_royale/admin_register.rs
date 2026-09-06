use crate::presentation::battle_royale_announcer::BattleRoyaleAnnouncer;
use crate::presentation::command::battle_royale;
use crate::presentation::command::{CommandResult, ParseError};
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use application::use_case::register_battle_royale_venue_use_case::RegisterBattleRoyaleVenueUseCase;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use domain::value_object::battle_royale::battle_schedule::BattleSchedule;
use fluent::fluent_args;
use serenity::all::{
    ChannelId, ChannelType, CommandInteraction, CommandOptionType, Context, CreateCommandOption,
    CreateInteractionResponseFollowup, Mentionable, ResolvedOption,
};
use tracing::info;

pub struct Arguments {
    announcement_channel_id: ChannelId,
}

pub fn parse(options: &[ResolvedOption<'_>]) -> Result<Arguments, ParseError> {
    let command_option_extractor = CommandOptionExtractor::new(options);
    let announcement_channel_id = command_option_extractor.get_channel_id("channel")?;

    Ok(Arguments {
        announcement_channel_id,
    })
}

pub fn sub_command_specification(fluent_proxy: &FluentProxy) -> CreateCommandOption {
    let channel_option = CreateCommandOption::new(
        CommandOptionType::Channel,
        "channel",
        fluent_proxy.get_message("battle-royale--command-option--channel--description", None),
    )
    .required(true)
    .channel_types(vec![ChannelType::Text]);

    CreateCommandOption::new(
        CommandOptionType::SubCommand,
        "register",
        fluent_proxy.get_message("battle-royale--command--admin-register--description", None),
    )
    .add_sub_option(channel_option)
}

pub async fn run(
    register_battle_royale_venue_use_case: &RegisterBattleRoyaleVenueUseCase,
    battle_royale_announcer: &BattleRoyaleAnnouncer,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
    arguments: Arguments,
) -> CommandResult {
    // The registration concerns the guild as a whole, so it is never shown to the members
    interaction.defer_ephemeral(&context.http).await?;

    if !battle_royale::ensure_administrator(fluent_proxy, context, interaction).await? {
        return Ok(());
    }

    let now = Utc::now();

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

    let announcement_channel_id = arguments.announcement_channel_id;
    let use_case_result = register_battle_royale_venue_use_case.run(
        &guild_id.to_string(),
        &announcement_channel_id.to_string(),
        &now,
    );

    if use_case_result.is_updated {
        info!(
            "Moved the battle royale venue of guild {} to channel {}",
            guild_id, announcement_channel_id
        );
    } else {
        info!(
            "Registered guild {} as a battle royale venue announcing to channel {}",
            guild_id, announcement_channel_id
        );
    }

    // The hour is the domain's rule; how it reads on screen belongs to this layer
    let battle_time = format!("{:02}:00", BattleSchedule::BATTLE_HOUR_IN_TOKYO);
    let fluent_args = fluent_args![
        "channel" => announcement_channel_id.mention().to_string(),
        "battle-time" => battle_time.as_str(),
    ];
    let message_key = if use_case_result.is_updated {
        "battle-royale--response--venue-updated"
    } else {
        "battle-royale--response--venue-registered"
    };
    let response_message = fluent_proxy.get_message(message_key, Some(&fluent_args));

    interaction
        .create_followup(
            &context.http,
            CreateInteractionResponseFollowup::new().content(response_message),
        )
        .await?;

    battle_royale_announcer
        .announce_venue_registered(
            &context.http,
            &announcement_channel_id.to_string(),
            &battle_time,
            use_case_result.is_updated,
        )
        .await;

    Ok(())
}
