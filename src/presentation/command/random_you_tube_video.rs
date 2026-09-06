use crate::presentation::command::{CommandResult, ParseError};
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use crate::presentation::common::duration_formatter::format_duration;
use application::use_case::get_random_you_tube_video_use_case;
use application::use_case::get_random_you_tube_video_use_case::GetRandomYouTubeVideoUseCase;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use domain::value_object::you_tube::channel_handle;
use domain::value_object::you_tube::channel_handle::ChannelHandle;
use fluent::fluent_args;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommand, CreateCommandOption,
    CreateInteractionResponseFollowup, ResolvedOption,
};

pub struct Arguments {
    handle: String,
}

pub fn parse(options: &[ResolvedOption<'_>]) -> Result<Arguments, ParseError> {
    let command_option_extractor = CommandOptionExtractor::new(options);
    let handle = command_option_extractor.get_string("handle")?.to_string();

    Ok(Arguments { handle })
}

pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    let handle_option = CreateCommandOption::new(
        CommandOptionType::String,
        "handle",
        fluent_proxy.get_message(
            "random-you-tube-video--command-option--handle--description",
            None,
        ),
    )
    .required(true)
    .min_length(ChannelHandle::MIN_LENGTH as u16)
    .max_length(ChannelHandle::MAX_LENGTH as u16);

    CreateCommand::new("random-youtube-video")
        .description(fluent_proxy.get_message("random-you-tube-video--command--description", None))
        .add_option(handle_option)
}

pub async fn run(
    get_random_you_tube_video_use_case: &GetRandomYouTubeVideoUseCase,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
    arguments: Arguments,
) -> CommandResult {
    interaction.defer(&context.http).await?;

    let now = Utc::now();

    let handle = match ChannelHandle::try_new(arguments.handle) {
        Ok(handle) => handle,
        Err(channel_handle::Error::InvalidLength(_min, _max, _length)) => {
            let error_message = fluent_proxy
                .get_message("random-you-tube-video--error--invalid-channel-handle", None);
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        }
    };

    let output = match get_random_you_tube_video_use_case.run(&handle, &now).await {
        Ok(video) => video,
        Err(get_random_you_tube_video_use_case::Error::ChannelNotFound) => {
            let error_message =
                fluent_proxy.get_message("random-you-tube-video--error--channel-not-found", None);
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        }
        Err(get_random_you_tube_video_use_case::Error::VideoNotFound) => {
            let error_message =
                fluent_proxy.get_message("random-you-tube-video--error--video-not-found", None);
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
    let video = output.you_tube_video;

    let title = video.title();
    let duration = format_duration(video.duration());
    let view_count = video.view_count().to_string();
    let published_at = video
        .published_at()
        .with_timezone(&chrono_tz::Asia::Tokyo)
        .to_rfc3339();

    let fluent_args = fluent_args![
        "title" => title,
        "duration" => duration,
        "view-count" => view_count,
        "published-at" => published_at,
        "url" => video.video_url(),
    ];
    let video_message =
        fluent_proxy.get_message("random-you-tube-video--response--video", Some(&fluent_args));

    let fluent_args = fluent_args![
        "channel-title" => output.you_tube_channel.title(),
        "channel-handle" => handle.handle(),
        "videos" => video_message,
    ];
    let result_message =
        fluent_proxy.get_message("random-you-tube-video--response--body", Some(&fluent_args));

    let response_message = CreateInteractionResponseFollowup::new().content(result_message);
    interaction
        .create_followup(&context.http, response_message)
        .await?;

    Ok(())
}
