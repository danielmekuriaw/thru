//! Google (Gemini) adapter.

use crate::{ProviderError, ProviderResponse};
use serde::{Deserialize, Serialize};
use thru_core::response::TokenUsage;

const DEFAULT_MODEL: &str = "gemini-2.5-flash";

fn api_url(model: &str, api_key: &str) -> String {
    format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model, api_key
    )
}

#[derive(Serialize)]
struct Request {
    contents: Vec<Content>,
    #[serde(rename = "systemInstruction", skip_serializing_if = "Option::is_none")]
    system_instruction: Option<Content>,
}

#[derive(Serialize, Deserialize)]
struct Content {
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<String>,
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize)]
struct Part {
    text: String,
}

#[derive(Deserialize)]
struct Response {
    candidates: Option<Vec<Candidate>>,
    #[serde(rename = "usageMetadata")]
    usage_metadata: Option<UsageMetadata>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Option<Content>,
}

#[derive(Deserialize)]
struct UsageMetadata {
    #[serde(rename = "promptTokenCount")]
    prompt_token_count: Option<u64>,
    #[serde(rename = "candidatesTokenCount")]
    candidates_token_count: Option<u64>,
}

pub fn ask(system_prompt: &str, user_message: &str) -> Result<ProviderResponse, ProviderError> {
    let api_key =
        std::env::var("GOOGLE_API_KEY").map_err(|_| ProviderError::MissingApiKey("GOOGLE_API_KEY".into()))?;

    let body = Request {
        contents: vec![Content {
            role: Some("user".to_string()),
            parts: vec![Part {
                text: user_message.to_string(),
            }],
        }],
        system_instruction: if system_prompt.is_empty() {
            None
        } else {
            Some(Content {
                role: None,
                parts: vec![Part {
                    text: system_prompt.to_string(),
                }],
            })
        },
    };

    let client = reqwest::blocking::Client::new();
    let url = api_url(DEFAULT_MODEL, &api_key);
    let resp = client
        .post(&url)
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
        .candidates
        .unwrap_or_default()
        .into_iter()
        .filter_map(|c| c.content)
        .flat_map(|c| c.parts)
        .map(|p| p.text)
        .collect::<Vec<_>>()
        .join("");

    if text.is_empty() {
        return Err(ProviderError::ParseError("empty response".into()));
    }

    let token_usage = parsed.usage_metadata.map(|u| TokenUsage {
        input_tokens: u.prompt_token_count,
        output_tokens: u.candidates_token_count,
    });

    Ok(ProviderResponse {
        text,
        model: DEFAULT_MODEL.to_string(),
        token_usage,
    })
}
