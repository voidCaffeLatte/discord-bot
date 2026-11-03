use crate::presentation::command::{CommandResult, ParseError};
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use application::use_case::generate_ai_image_use_case::{GenerateAIImageUseCase, UseCaseError};
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use domain::model::image_generation_activity::ImageGenerationActivity;
use domain::value_object::user_id::UserId;
use fluent::fluent_args;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateAttachment, CreateCommand,
    CreateCommandOption, CreateInteractionResponseFollowup, ResolvedOption,
};

pub struct Arguments {
    prompt: String,
}

pub fn parse(options: &[ResolvedOption<'_>]) -> Result<Arguments, ParseError> {
    let command_option_extractor = CommandOptionExtractor::new(options);
    let prompt = command_option_extractor.get_string("prompt")?.to_string();

    Ok(Arguments { prompt })
}

pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    let prompt_option = CreateCommandOption::new(
        CommandOptionType::String,
        "prompt",
        fluent_proxy.get_message("ai-image--command-option--prompt--description", None),
    )
    .required(true)
    .min_length(1)
    .max_length(250);

    let fluent_args = fluent_args![
        "execution-limit" => ImageGenerationActivity::MAX_COUNT_PER_DAY.to_string()
    ];
    let command_description =
        fluent_proxy.get_message("ai-image--command--description", Some(&fluent_args));
    CreateCommand::new("ai-image")
        .description(command_description)
        .add_option(prompt_option)
}

pub async fn run(
    generate_ai_image_use_case: &GenerateAIImageUseCase,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
    arguments: Arguments,
) -> CommandResult {
    interaction.defer(&context.http).await?;

    let now = Utc::now();

    let user_id = UserId(interaction.user.id.to_string());

    let use_case_result = match generate_ai_image_use_case
        .run(&user_id, &arguments.prompt, &now)
        .await
    {
        Ok(result) => result,
        Err(UseCaseError::GenerationCountExceeded) => {
            let error_message =
                fluent_proxy.get_message("ai-image--error--execution-limit-exceeded", None);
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

    let fluent_args = fluent_args![
        "prompt" => arguments.prompt.as_str(),
    ];
    let response_message = fluent_proxy.get_message("ai-image--response--body", Some(&fluent_args));

    let file_extension = use_case_result
        .mime_type
        .strip_prefix("image/")
        .unwrap_or("png");
    let file_name = format!("response.{}", file_extension);

    let followup_response = CreateInteractionResponseFollowup::new()
        .content(response_message)
        .add_file(CreateAttachment::bytes(
            use_case_result.image_bytes,
            file_name,
        ));

    interaction
        .create_followup(&context.http, followup_response)
        .await?;

    Ok(())
}
