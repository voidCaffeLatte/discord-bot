use crate::presentation::command::{CommandResult, ParseError};
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use application::repository::ai_chat_character_repository::AIChatCharacterRepository;
use application::use_case::chat_ai_characters_use_case;
use application::use_case::chat_ai_characters_use_case::ChatAICharactersUseCase;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use common::unique_collection::UniqueCollection;
use domain::model::ai_chat_character;
use domain::value_object::user_id::UserId;
use fluent::fluent_args;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateAttachment, CreateCommand,
    CreateCommandOption, CreateInteractionResponseFollowup, ResolvedOption,
};

const MAX_MESSAGE_LENGTH: usize = 1950;
const MAX_AI_CHAT_CHARACTER_COUNT: u32 = 5;

pub struct Arguments {
    character_ids: UniqueCollection<ai_chat_character::Id>,
    theme: String,
}

pub fn parse(options: &[ResolvedOption<'_>]) -> Result<Arguments, ParseError> {
    let command_option_extractor = CommandOptionExtractor::new(options);

    let character_ids = (1..=MAX_AI_CHAT_CHARACTER_COUNT)
        .map(|index| format!("character-id-{}", index))
        .filter_map(|key| command_option_extractor.get_integer(&key).ok())
        .map(|character_id| {
            u32::try_from(character_id)
                .map(ai_chat_character::Id)
                .map_err(|_| ParseError::OutOfRange("character-id"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let character_ids = UniqueCollection::new(character_ids);

    let theme = command_option_extractor.get_string("theme")?.to_string();

    Ok(Arguments {
        character_ids,
        theme,
    })
}

pub fn specification(
    ai_chat_character_repository: &dyn AIChatCharacterRepository,
    fluent_proxy: &FluentProxy,
) -> CreateCommand {
    let mut command_options: Vec<CreateCommandOption> = (1..=MAX_AI_CHAT_CHARACTER_COUNT)
        .map(|index| {
            let fluent_args = fluent_args![
                "index" => index,
            ];

            let mut character_type_option = CreateCommandOption::new(
                CommandOptionType::Integer,
                format!("character-id-{}", index),
                fluent_proxy.get_message(
                    "ai-conversation--command-option--character-id--description",
                    Some(&fluent_args),
                ),
            )
            .required(index <= 2);

            for ai_chat_character in ai_chat_character_repository.get_all() {
                character_type_option = character_type_option.add_int_choice(
                    ai_chat_character.display_name(),
                    ai_chat_character.id().0.try_into().unwrap(),
                ); // TODO: Handle error
            }

            character_type_option
        })
        .collect();

    command_options.insert(
        0,
        CreateCommandOption::new(
            CommandOptionType::String,
            "theme",
            fluent_proxy.get_message("ai-conversation--command-option--theme--description", None),
        )
        .required(true)
        .min_length(1)
        .max_length(150),
    );

    // TODO: Describe execution limit
    CreateCommand::new("ai-conversation")
        .description(fluent_proxy.get_message("ai-conversation--command--description", None))
        .set_options(command_options)
}

pub async fn run(
    chat_ai_characters_use_case: &ChatAICharactersUseCase,
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
    arguments: Arguments,
) -> CommandResult {
    interaction.defer(&context.http).await?;

    let now = Utc::now();

    let user_id = UserId(interaction.user.id.to_string());

    let use_case_result = chat_ai_characters_use_case
        .run(&user_id, &arguments.character_ids, &arguments.theme, &now)
        .await;
    let use_case_result = match use_case_result {
        Ok(result) => result,
        Err(chat_ai_characters_use_case::Error::ChatCountExceeded) => {
            let error_message =
                fluent_proxy.get_message("ai-conversation--error--execution-limit-exceeded", None);
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        }
        Err(chat_ai_characters_use_case::Error::CharacterCountNotEnough) => {
            let error_message = fluent_proxy
                .get_message("ai-conversation--error--character-count-not-enough", None);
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
            .get_message("ai-conversation--response--no-reference", None)
            .to_string(),
        Some(references) => references
            .iter()
            .map(|reference| {
                let fluent_args = fluent_args![
                    "title" => reference.title(),
                    "url" => reference.url(),
                ];
                fluent_proxy.get_message(
                    "ai-conversation--response--reference-item",
                    Some(&fluent_args),
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
    };

    let fluent_args = fluent_args![
        "theme" => arguments.theme.as_str(),
        "ai-conversation" => use_case_result.ai_text.text(),
        "reference-items" => reference_items_message,
    ];

    let response_body =
        fluent_proxy.get_message("ai-conversation--response--body", Some(&fluent_args));

    let is_message_length_exceeded = response_body.chars().count() > MAX_MESSAGE_LENGTH;
    let response_message = if is_message_length_exceeded {
        fluent_proxy
            .get_message("ai-conversation--response--message-length-exceeded", None)
            .to_string()
    } else {
        response_body.to_string()
    };

    let mut followup_response = CreateInteractionResponseFollowup::new().content(response_message);
    if is_message_length_exceeded {
        let attachment = CreateAttachment::bytes(response_body.as_bytes(), "response.md");
        followup_response = followup_response.add_file(attachment);
    }

    interaction
        .create_followup(&context.http, followup_response)
        .await?;

    Ok(())
}
