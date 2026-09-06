#[derive(Debug, thiserror::Error)]
pub enum GenerateTextError {
    #[error(transparent)]
    RequestFailed(#[from] SendRequestError),

    #[error(transparent)]
    ExtractionFailed(#[from] ExtractResponseError),
}

#[derive(Debug, thiserror::Error)]
pub enum GenerateStructuredTextError {
    #[error(transparent)]
    RequestFailed(#[from] SendRequestError),

    #[error(transparent)]
    ExtractionFailed(#[from] ExtractResponseError),

    #[error("failed to parse Gemini API response as JSON")]
    JsonParseError(#[source] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum GenerateImageError {
    #[error(transparent)]
    RequestFailed(#[from] SendRequestError),

    #[error(transparent)]
    ExtractionFailed(#[from] ExtractImageResponseError),
}

#[derive(Debug, thiserror::Error)]
pub enum SendRequestError {
    #[error("failed to send HTTP request to Gemini API")]
    HttpRequestFailed(#[source] anyhow::Error),

    #[error("API returned HTTP {status}: {body}")]
    HttpStatusError {
        status: reqwest::StatusCode,
        body: String,
    },

    #[error("failed to parse Gemini API response as JSON")]
    JsonParseError(#[source] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum ExtractResponseError {
    #[error("API returned no candidates")]
    NoCandidates,

    #[error("candidate contained no text")]
    NoText,
}

#[derive(Debug, thiserror::Error)]
pub enum ExtractImageResponseError {
    #[error("API returned no candidates")]
    NoCandidates,

    #[error("candidate contained no image")]
    NoImage,

    #[error("failed to decode base64 image data from Gemini API response")]
    Base64DecodeError(#[source] anyhow::Error),
}
