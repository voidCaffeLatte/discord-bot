use crate::presentation::command::{CommandResult, ParseError};
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use application::repository::ai_chat_character_repository::AIChatCharacterRepository;
use application::use_case;
use application::use_case::chat_ai_use_case::ChatAIUseCase;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use domain::model::ai_chat_character;
use domain::value_object::user_id::UserId;
use fluent::fluent_args;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateAttachment, CreateCommand,
    CreateCommandOption, CreateInteractionResponseFollowup, ResolvedOption,
};

const MAX_MESSAGE_LENGTH: usize = 1950;

pub struct Arguments {
    character_id: ai_chat_character::Id,
    message: String,
}

pub fn parse(options: &[ResolvedOption<'_>]) -> Result<Arguments, ParseError> {
    let command_option_extractor = CommandOptionExtractor::new(options);

    let character_id = command_option_extractor.get_integer("character-id")?;
    let character_id = u32::try_from(character_id)
        .map(ai_chat_character::Id)
        .map_err(|_| ParseError::OutOfRange("character-id"))?;

    let message = command_option_extractor.get_string("message")?.to_string();

    Ok(Arguments {
        character_id,
        message,
    })
}

pub fn specification(
    ai_chat_character_repository: &dyn AIChatCharacterRepository,
    fluent_proxy: &FluentProxy,
) -> CreateCommand {
    let mut character_type_option = CreateCommandOption::new(
        CommandOptionType::Integer,
        "character-id",
        fluent_proxy.get_message("ai-chat--command-option--character-id--description", None),
    )
    .required(true);

    for ai_chat_character in ai_chat_character_repository.get_all() {
        character_type_option = character_type_option.add_int_choice(
            ai_chat_character.display_name(),
            ai_chat_character.id().0.try_into().unwrap(),
        ) // TODO: Handle error
    }

    let message_option = CreateCommandOption::new(
        CommandOptionType::String,
        "message",
        fluent_proxy.get_message("ai-chat--command-option--message--description", None),
    )
    .required(true)
    .min_length(1)
    .max_length(400);

    // TODO: Describe execution limit
    CreateCommand::new("ai-chat")
        .description(fluent_proxy.get_message("ai-chat--command--description", None))
        .add_option(character_type_option)
        .add_option(message_option)
}

pub async fn run(
    chat_ai_use_case: &ChatAIUseCase,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
    arguments: Arguments,
) -> CommandResult {
    interaction.defer(&context.http).await?;

    let now = Utc::now();

    let user_id = UserId(interaction.user.id.to_string());
    let user_name = interaction
        .member
        .as_ref()
        .and_then(|member| member.nick.clone())
        .or_else(|| interaction.user.global_name.clone())
        .unwrap_or(
            fluent_proxy
                .get_message("ai-chat--user-name--default", None)
                .to_string(),
        );

    let use_case_result = match chat_ai_use_case
        .run(
            &user_id,
            &user_name,
            arguments.character_id,
            &arguments.message,
            &now,
        )
        .await
    {
        Ok(result) => result,
        Err(use_case::chat_ai_use_case::UseCaseError::ChatCountExceeded) => {
            let error_message =
                fluent_proxy.get_message("ai-chat--error--execution-limit-exceeded", None);
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        }
        Err(use_case::chat_ai_use_case::UseCaseError::CharacterNotFound) => {
            let error_message =
                fluent_proxy.get_message("ai-chat--error--character-not-found", None);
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

    let reference_items_message = match use_case_result.ai_text.web_references() {
        None => fluent_proxy
            .get_message("ai-chat--response--no-reference", None)
            .to_string(),
        Some(references) => references
            .iter()
            .map(|reference| {
                let fluent_args = fluent_args![
                    "title" => reference.title(),
                    "url" => reference.url(),
                ];
                fluent_proxy.get_message("ai-chat--response--reference-item", Some(&fluent_args))
            })
            .collect::<Vec<_>>()
            .join("\n"),
    };

    let fluent_args = fluent_args![
        "user-name" => user_name,
        "user-message" => arguments.message.as_str(),
        "ai-character-name" => use_case_result.ai_character_name,
        "ai-message" => use_case_result.ai_text.text(),
        "reference-items" => reference_items_message,
    ];

    let body = fluent_proxy.get_message("ai-chat--response--body", Some(&fluent_args));

    let is_message_length_exceeded = body.chars().count() > MAX_MESSAGE_LENGTH;
    let result_message = if is_message_length_exceeded {
        fluent_proxy
            .get_message("ai-chat--response--message-length-exceeded", None)
            .to_string()
    } else {
        body.to_string()
    };

    let mut followup_response = CreateInteractionResponseFollowup::new().content(result_message);
    if is_message_length_exceeded {
        let attachment = CreateAttachment::bytes(body.as_bytes(), "response.md");
        followup_response = followup_response.add_file(attachment);
    }

    interaction
        .create_followup(&context.http, followup_response)
        .await?;
    Ok(())
}
