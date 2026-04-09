//! OpenAI (GPT) adapter.

use crate::{ProviderError, ProviderResponse};
use serde::{Deserialize, Serialize};
use thru_core::response::TokenUsage;

const API_URL: &str = "https://api.openai.com/v1/chat/completions";
const DEFAULT_MODEL: &str = "gpt-4o";

#[derive(Serialize)]
struct Request {
    model: String,
    messages: Vec<Message>,
    max_tokens: u32,
}

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Response {
    choices: Vec<Choice>,
    model: String,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: ChoiceMessage,
}

#[derive(Deserialize)]
struct ChoiceMessage {
    content: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    prompt_tokens: Option<u64>,
    completion_tokens: Option<u64>,
}

pub fn ask(system_prompt: &str, user_message: &str) -> Result<ProviderResponse, ProviderError> {
    let api_key =
        std::env::var("OPENAI_API_KEY").map_err(|_| ProviderError::MissingApiKey("OPENAI_API_KEY".into()))?;

    let body = Request {
        model: DEFAULT_MODEL.to_string(),
        messages: vec![
            Message {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            Message {
                role: "user".to_string(),
                content: user_message.to_string(),
            },
        ],
        max_tokens: 4096,
    };

    let client = reqwest::blocking::Client::new();
    let resp = client
        .post(API_URL)
        .header("Authorization", format!("Bearer {}", api_key))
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
        .choices
        .into_iter()
        .filter_map(|c| c.message.content)
        .collect::<Vec<_>>()
        .join("");

    let token_usage = parsed.usage.map(|u| TokenUsage {
        input_tokens: u.prompt_tokens,
        output_tokens: u.completion_tokens,
    });

    Ok(ProviderResponse {
        text,
        model: parsed.model,
        token_usage,
    })
}
