use crate::presentation::command::{CommandResult, ParseError};
use crate::presentation::common::command_option_extractor;
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use crate::presentation::common::duration_formatter::format_duration;
use application::use_case::get_random_twitch_clip_use_case;
use application::use_case::get_random_twitch_clip_use_case::GetRandomTwitchClipUseCase;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use domain::value_object::twitch::user_login_id;
use domain::value_object::twitch::user_login_id::UserLoginId;
use fluent::fluent_args;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommand, CreateCommandOption,
    CreateInteractionResponseFollowup, ResolvedOption,
};

pub struct Arguments {
    user_id: String,
    amount: usize,
}

pub fn parse(options: &[ResolvedOption<'_>]) -> Result<Arguments, ParseError> {
    let command_option_extractor = CommandOptionExtractor::new(options);

    let user_id = command_option_extractor.get_string("user-id")?.to_string();

    let amount = match command_option_extractor.get_integer("amount") {
        Ok(amount) => usize::try_from(amount).map_err(|_| ParseError::OutOfRange("amount"))?,
        Err(command_option_extractor::GetIntegerError::OptionNotFound(_)) => 1,
        Err(error) => return Err(error.into()),
    };

    Ok(Arguments { user_id, amount })
}

pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    let command_option_description = fluent_proxy.get_message(
        "random-twitch-clip--command-option--user-id--description",
        None,
    );
    let user_id = CreateCommandOption::new(
        CommandOptionType::String,
        "user-id",
        command_option_description,
    )
    .required(true)
    .min_length(1)
    .max_length(50);

    let command_option_description = fluent_proxy.get_message(
        "random-twitch-clip--command-option--amount--description",
        None,
    );
    let amount = CreateCommandOption::new(
        CommandOptionType::Integer,
        "amount",
        command_option_description,
    )
    .required(false)
    .min_int_value(1)
    .max_int_value(3);

    let command_description =
        fluent_proxy.get_message("random-twitch-clip--command--description", None);
    CreateCommand::new("random-twitch-clip")
        .description(command_description)
        .add_option(user_id)
        .add_option(amount)
}

pub async fn run(
    get_random_twitch_clip_use_case: &GetRandomTwitchClipUseCase,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
    arguments: Arguments,
) -> CommandResult {
    interaction.defer(&context.http).await?;

    let now = Utc::now();

    let user_id = match UserLoginId::try_new(arguments.user_id) {
        Ok(user_id) => user_id,
        Err(user_login_id::Error::InvalidFormat | user_login_id::Error::Empty) => {
            let error_message =
                fluent_proxy.get_message("random-twitch-clip--error--invalid-user-id", None);
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        }
    };

    let clips = match get_random_twitch_clip_use_case
        .run(&user_id, arguments.amount, &now)
        .await
    {
        Ok(result) if !result.is_empty() => result,
        Ok(_) => {
            let error_message = fluent_proxy
                .get_message("random-twitch-clip--error--clip-not-found", None)
                .to_string();
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        }
        Err(get_random_twitch_clip_use_case::Error::UserNotFound) => {
            let error_message = fluent_proxy
                .get_message("random-twitch-clip--error--user-not-found", None)
                .to_string();
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        }
        Err(error) => return Err(error.into()),
    };

    let clips_message = clips.iter().map(|clip| {
        let fluent_args = fluent_args![
            "title" => clip.title(),
            "duration" => format_duration(clip.duration()),
            "view-count" => clip.view_count(),
            "created-at" => clip.created_at().with_timezone(&chrono_tz::Asia::Tokyo).to_rfc3339(),
            "url" => clip.url(),
        ];
        fluent_proxy.get_message("random-twitch-clip--response--clip", Some(&fluent_args))
    }).collect::<Vec<_>>().join("\n");

    let fluent_args = fluent_args![
        "user-login-id" => user_id.id(),
        "clips" => clips_message,
    ];
    let result_message =
        fluent_proxy.get_message("random-twitch-clip--response--body", Some(&fluent_args));

    let followup_response = CreateInteractionResponseFollowup::new().content(result_message);
    interaction
        .create_followup(&context.http, followup_response)
        .await?;
    Ok(())
}
