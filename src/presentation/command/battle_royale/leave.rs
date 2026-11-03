use crate::presentation::battle_royale_announcer::{BattleRoyaleAnnouncer, ParticipationNotice};
use crate::presentation::command::CommandResult;
use application::use_case::leave_battle_royale_use_case;
use application::use_case::leave_battle_royale_use_case::LeaveBattleRoyaleUseCase;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use domain::value_object::user_id::UserId;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommandOption,
    CreateInteractionResponseFollowup,
};

pub fn sub_command_specification(fluent_proxy: &FluentProxy) -> CreateCommandOption {
    CreateCommandOption::new(
        CommandOptionType::SubCommand,
        "leave",
        fluent_proxy.get_message("battle-royale--command--leave--description", None),
    )
}

pub async fn run(
    leave_battle_royale_use_case: &LeaveBattleRoyaleUseCase,
    battle_royale_announcer: &BattleRoyaleAnnouncer,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
) -> CommandResult {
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

    let participant_id = UserId(interaction.user.id.to_string());
    let participant_display_name = interaction
        .member
        .as_ref()
        .and_then(|member| member.nick.clone())
        .or_else(|| interaction.user.global_name.clone())
        .unwrap_or_else(|| interaction.user.name.clone());

    let use_case_result = leave_battle_royale_use_case
        .run(&guild_id.to_string(), &participant_id, &Utc::now())
        .await;
    let use_case_result = match use_case_result {
        Ok(use_case_result) => use_case_result,
        Err(error) => {
            let message_key = match error {
                leave_battle_royale_use_case::Error::NotRecruiting => {
                    "battle-royale--error--not-recruiting"
                }
                leave_battle_royale_use_case::Error::AlreadyClosed => {
                    "battle-royale--error--already-closed"
                }
                leave_battle_royale_use_case::Error::CombatantNotFound => {
                    "battle-royale--error--character-not-registered"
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

    let response_message =
        fluent_proxy.get_message("battle-royale--response--character-removed", None);
    interaction
        .create_followup(
            &context.http,
            CreateInteractionResponseFollowup::new().content(response_message),
        )
        .await?;

    battle_royale_announcer
        .announce_participation(
            &context.http,
            &use_case_result.announcement_channel_id,
            ParticipationNotice::Left {
                participant_display_name: &participant_display_name,
                combatant_count: use_case_result.combatant_count,
            },
        )
        .await;

    Ok(())
}
