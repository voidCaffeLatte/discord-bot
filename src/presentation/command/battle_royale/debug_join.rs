use crate::presentation::battle_royale_announcer::{BattleRoyaleAnnouncer, ParticipationNotice};
use crate::presentation::command::battle_royale;
use crate::presentation::command::{CommandResult, ParseError};
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use application::use_case::join_battle_royale_for_test_use_case;
use application::use_case::join_battle_royale_for_test_use_case::JoinBattleRoyaleForTestUseCase;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use domain::model::battle_royale::{BattleRoyale, CombatantRegistration};
use fluent::fluent_args;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommandOption,
    CreateInteractionResponseFollowup, ResolvedOption,
};

const MAX_TEST_NAME_LENGTH: u16 = 32;
const MAX_CHARACTER_PROFILE_LENGTH: u16 = 300;

/// Registers a combatant nobody owns, so that an administrator alone can fill a roster and try a
/// round out.
pub struct Arguments {
    test_name: String,
    character_profile: String,
}

pub fn parse(options: &[ResolvedOption<'_>]) -> Result<Arguments, ParseError> {
    let command_option_extractor = CommandOptionExtractor::new(options);
    let test_name = command_option_extractor.get_string("name")?.to_string();
    let character_profile = command_option_extractor
        .get_string("character")?
        .to_string();

    Ok(Arguments {
        test_name,
        character_profile,
    })
}

pub fn sub_command_specification(fluent_proxy: &FluentProxy) -> CreateCommandOption {
    let name_option = CreateCommandOption::new(
        CommandOptionType::String,
        "name",
        fluent_proxy.get_message(
            "battle-royale--command-option--debug-name--description",
            None,
        ),
    )
    .required(true)
    .min_length(1)
    .max_length(MAX_TEST_NAME_LENGTH);

    let character_option = CreateCommandOption::new(
        CommandOptionType::String,
        "character",
        fluent_proxy.get_message(
            "battle-royale--command-option--debug-character--description",
            None,
        ),
    )
    .required(true)
    .min_length(1)
    .max_length(MAX_CHARACTER_PROFILE_LENGTH);

    CreateCommandOption::new(
        CommandOptionType::SubCommand,
        "join",
        fluent_proxy.get_message("battle-royale--command--debug-join--description", None),
    )
    .add_sub_option(name_option)
    .add_sub_option(character_option)
}

pub async fn run(
    join_battle_royale_for_test_use_case: &JoinBattleRoyaleForTestUseCase,
    battle_royale_announcer: &BattleRoyaleAnnouncer,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
    arguments: Arguments,
) -> CommandResult {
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

    let use_case_result = join_battle_royale_for_test_use_case.run(
        &guild_id.to_string(),
        &arguments.test_name,
        &arguments.character_profile,
        &now,
    );
    let use_case_result = match use_case_result {
        Ok(use_case_result) => use_case_result,
        Err(error) => {
            let error_message = match error {
                join_battle_royale_for_test_use_case::Error::NotRecruiting => {
                    fluent_proxy.get_message("battle-royale--error--not-recruiting", None)
                }
                join_battle_royale_for_test_use_case::Error::AlreadyClosed => {
                    fluent_proxy.get_message("battle-royale--error--already-closed", None)
                }
                join_battle_royale_for_test_use_case::Error::RosterFull => {
                    let fluent_args = fluent_args![
                        "maximum-combatant-count" => BattleRoyale::MAXIMUM_COMBATANT_COUNT,
                    ];
                    fluent_proxy
                        .get_message("battle-royale--error--roster-full", Some(&fluent_args))
                }
            };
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
        "test-name" => use_case_result.test_name.as_str(),
        "character-profile" => use_case_result.character_profile.as_str(),
        "combatant-count" => use_case_result.combatant_count,
    ];
    let message_key = match use_case_result.combatant_registration {
        CombatantRegistration::Created => "battle-royale--response--test-character-registered",
        CombatantRegistration::Updated => "battle-royale--response--test-character-updated",
    };
    let response_message = fluent_proxy.get_message(message_key, Some(&fluent_args));

    interaction
        .create_followup(
            &context.http,
            CreateInteractionResponseFollowup::new().content(response_message),
        )
        .await?;

    // A stand-in is announced like anybody else, so that the notice itself gets tried out too
    let participation_notice = match use_case_result.combatant_registration {
        CombatantRegistration::Created => ParticipationNotice::Joined {
            participant_display_name: &use_case_result.test_name,
            combatant_count: use_case_result.combatant_count,
        },
        CombatantRegistration::Updated => ParticipationNotice::Rewrote {
            participant_display_name: &use_case_result.test_name,
            combatant_count: use_case_result.combatant_count,
        },
    };
    battle_royale_announcer
        .announce_participation(
            &context.http,
            &use_case_result.announcement_channel_id,
            participation_notice,
        )
        .await;

    Ok(())
}
