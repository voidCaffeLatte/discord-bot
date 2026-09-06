use application::gateway::ai_structured_text_generation_gateway::{
    AIStructuredTextGenerationGateway, GatewayError as StructuredGatewayError, StructuredAIText,
};
use application::gateway::ai_text_generation_gateway::GatewayError;
use application::gateway::ai_text_generation_gateway::{AITextGenerationGateway, Message, Role};
use async_trait::async_trait;
use domain::value_object::ai_text::{AIText, WebReference};
use gemini::GeminiClient;

pub struct GeminiTextGenerationGateway {
    client: GeminiClient,
}

impl GeminiTextGenerationGateway {
    pub fn new(client: GeminiClient) -> Self {
        Self { client }
    }

    fn build_request(messages: &[Message], system_instruction: &str) -> gemini::types::TextRequest {
        gemini::types::TextRequest {
            messages: messages
                .iter()
                .map(|message| gemini::types::Message {
                    role: match message.role() {
                        Role::User => gemini::types::Role::User,
                        Role::Model => gemini::types::Role::Model,
                    },
                    text: message.message().to_string(),
                })
                .collect(),
            system_instruction: Some(system_instruction.to_string()),
            tools: vec![
                gemini::types::Tool::GoogleSearch,
                gemini::types::Tool::UrlContext,
            ],
        }
    }

    fn extract_web_references(
        grounding: Option<gemini::types::Grounding>,
    ) -> Option<Vec<WebReference>> {
        grounding
            .map(|grounding| {
                grounding
                    .chunks
                    .iter()
                    .map(|chunk| WebReference::new(chunk.title.clone(), chunk.uri.clone()))
                    .collect()
            })
            .filter(|web_references: &Vec<WebReference>| !web_references.is_empty())
    }

    fn map_text_error(error: gemini::GenerateTextError) -> GatewayError {
        match error {
            gemini::GenerateTextError::RequestFailed(error) => match error {
                gemini::error::SendRequestError::HttpRequestFailed(error) => {
                    GatewayError::RequestFailed(error)
                }
                gemini::error::SendRequestError::HttpStatusError { status, body } => {
                    GatewayError::RequestFailed(anyhow::anyhow!("HTTP {status}: {body}"))
                }
                error @ gemini::error::SendRequestError::JsonParseError(_) => {
                    GatewayError::InvalidResponse(error.into())
                }
            },
            gemini::GenerateTextError::ExtractionFailed(error) => {
                GatewayError::InvalidResponse(error.into())
            }
        }
    }

    fn map_structured_text_error(
        error: gemini::GenerateStructuredTextError,
    ) -> StructuredGatewayError {
        match error {
            gemini::GenerateStructuredTextError::RequestFailed(error) => match error {
                gemini::error::SendRequestError::HttpRequestFailed(error) => {
                    StructuredGatewayError::RequestFailed(error)
                }
                gemini::error::SendRequestError::HttpStatusError { status, body } => {
                    StructuredGatewayError::RequestFailed(anyhow::anyhow!("HTTP {status}: {body}"))
                }
                error @ gemini::error::SendRequestError::JsonParseError(_) => {
                    StructuredGatewayError::InvalidResponse(error.into())
                }
            },
            gemini::GenerateStructuredTextError::ExtractionFailed(error) => {
                StructuredGatewayError::InvalidResponse(error.into())
            }
            error @ gemini::GenerateStructuredTextError::JsonParseError(_) => {
                StructuredGatewayError::InvalidResponse(error.into())
            }
        }
    }
}

#[async_trait]
impl AITextGenerationGateway for GeminiTextGenerationGateway {
    async fn generate_text(
        &self,
        messages: &[Message],
        system_instruction: &str,
    ) -> Result<AIText, GatewayError> {
        let request = Self::build_request(messages, system_instruction);
        let response = self
            .client
            .generate_text(&request)
            .await
            .map_err(Self::map_text_error)?;
        let web_references = Self::extract_web_references(response.grounding);

        Ok(AIText::new(response.text, web_references))
    }
}

#[async_trait]
impl<T> AIStructuredTextGenerationGateway<T> for GeminiTextGenerationGateway
where
    T: schemars::JsonSchema + serde::de::DeserializeOwned + Send + Sync,
{
    async fn generate_structured_text(
        &self,
        messages: &[Message],
        system_instruction: &str,
    ) -> Result<StructuredAIText<T>, StructuredGatewayError> {
        let request = Self::build_request(messages, system_instruction);
        let response = self
            .client
            .generate_structured_text::<T>(&request)
            .await
            .map_err(Self::map_structured_text_error)?;
        let web_references = Self::extract_web_references(response.grounding);

        Ok(StructuredAIText::new(response.data, web_references))
    }
}
