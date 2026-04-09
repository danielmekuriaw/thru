//! Anthropic (Claude) adapter.

use crate::{ProviderError, ProviderResponse};
use serde::{Deserialize, Serialize};
use thru_core::response::TokenUsage;

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const DEFAULT_MODEL: &str = "claude-sonnet-4-20250514";

#[derive(Serialize)]
struct Request {
    model: String,
    max_tokens: u32,
    system: String,
    messages: Vec<Message>,
}

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Response {
    content: Vec<ContentBlock>,
    model: String,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct ContentBlock {
    text: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
}

pub fn ask(system_prompt: &str, user_message: &str) -> Result<ProviderResponse, ProviderError> {
    let api_key =
        std::env::var("ANTHROPIC_API_KEY").map_err(|_| ProviderError::MissingApiKey("ANTHROPIC_API_KEY".into()))?;

    let body = Request {
        model: DEFAULT_MODEL.to_string(),
        max_tokens: 4096,
        system: system_prompt.to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: user_message.to_string(),
        }],
    };

    let client = reqwest::blocking::Client::new();
    let resp = client
        .post(API_URL)
        .header("x-api-key", &api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()?;

    let status = resp.status().as_u16();
    if status != 200 {
        let body = resp.text().unwrap_or_default();
        return Err(ProviderError::ApiError { status, body });
    }

    let parsed: Response = resp
        .json()
        .map_err(|e| ProviderError::ParseError(e.to_string()))?;

    let text = parsed
        .content
        .into_iter()
        .filter_map(|b| b.text)
        .collect::<Vec<_>>()
        .join("");

    let token_usage = parsed.usage.map(|u| TokenUsage {
        input_tokens: u.input_tokens,
        output_tokens: u.output_tokens,
    });

    Ok(ProviderResponse {
        text,
        model: parsed.model,
        token_usage,
    })
}
