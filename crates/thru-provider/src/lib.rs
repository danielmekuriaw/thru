//! thru-provider: LLM provider adapters for the thru AI work state engine.
//!
//! Supports Anthropic (Claude), OpenAI (GPT), and Google (Gemini) via HTTP APIs.

pub mod anthropic;
pub mod google;
pub mod openai;

use thiserror::Error;
use thru_core::response::TokenUsage;

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("missing API key: set {0} environment variable")]
    MissingApiKey(String),
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("api error ({status}): {body}")]
    ApiError { status: u16, body: String },
    #[error("unexpected response format: {0}")]
    ParseError(String),
    #[error("unknown provider: {0}")]
    UnknownProvider(String),
}

/// The result of a provider call.
pub struct ProviderResponse {
    pub text: String,
    pub model: String,
    pub token_usage: Option<TokenUsage>,
}

/// Call a provider by name.
pub fn ask(
    provider_name: &str,
    system_prompt: &str,
    user_message: &str,
) -> Result<ProviderResponse, ProviderError> {
    match provider_name {
        "claude" | "anthropic" => anthropic::ask(system_prompt, user_message),
        "gpt" | "openai" => openai::ask(system_prompt, user_message),
        "gemini" | "google" => google::ask(system_prompt, user_message),
        other => Err(ProviderError::UnknownProvider(other.to_string())),
    }
}

/// List supported provider names.
pub fn supported_providers() -> &'static [&'static str] {
    &["claude", "anthropic", "gpt", "openai", "gemini", "google"]
}
