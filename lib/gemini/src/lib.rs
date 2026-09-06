pub mod client;
pub mod error;
pub mod types;

mod dto;

pub use client::GeminiClient;
pub use error::{GenerateImageError, GenerateStructuredTextError, GenerateTextError};
