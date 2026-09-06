use application::gateway::ai_image_generation_gateway::{
    AIIMageGenerationGateway, GatewayError, Image,
};
use async_trait::async_trait;
use gemini::GeminiClient;

pub struct GeminiImageGenerationGateway {
    client: GeminiClient,
}

impl GeminiImageGenerationGateway {
    pub fn new(client: GeminiClient) -> Self {
        Self { client }
    }

    fn map_error(error: gemini::GenerateImageError) -> GatewayError {
        match error {
            gemini::GenerateImageError::RequestFailed(error) => match error {
                gemini::error::SendRequestError::HttpRequestFailed(error) => {
                    GatewayError::RequestFailed(error)
                }
                gemini::error::SendRequestError::HttpStatusError { status, body } => {
                    GatewayError::RequestFailed(anyhow::anyhow!("HTTP {status}: {body}"))
                }
                error @ gemini::error::SendRequestError::JsonParseError(_) => {
                    GatewayError::GenerationFailed(error.into())
                }
            },
            gemini::GenerateImageError::ExtractionFailed(error) => match error {
                gemini::error::ExtractImageResponseError::Base64DecodeError(error) => {
                    GatewayError::InvalidResponse(error)
                }
                error @ (gemini::error::ExtractImageResponseError::NoCandidates
                | gemini::error::ExtractImageResponseError::NoImage) => {
                    GatewayError::GenerationFailed(error.into())
                }
            },
        }
    }
}

#[async_trait]
impl AIIMageGenerationGateway for GeminiImageGenerationGateway {
    async fn generate_image(&self, prompt: &str) -> Result<Image, GatewayError> {
        let response = self
            .client
            .generate_image(
                prompt,
                Some("Generate an image according to the user's instructions."),
            )
            .await
            .map_err(Self::map_error)?;

        Ok(Image {
            bytes: response.bytes,
            mime_type: response.mime_type,
        })
    }
}
