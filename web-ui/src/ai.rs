//! Optional AI help: code reviews, hints and interview questions, from
//! Claude, Gemini or OpenAI, whichever has an API key.

use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::catalog::Challenge;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Claude,
    Gemini,
    OpenAi,
}

impl Provider {
    fn default_model(self) -> &'static str {
        match self {
            Provider::Claude => "claude-opus-5-5",
            Provider::Gemini => "gemini-2.5-flash",
            Provider::OpenAi => "gpt-4o-mini",
        }
    }

    fn key_variables(self) -> &'static [&'static str] {
        match self {
            Provider::Claude => &["ANTHROPIC_API_KEY", "CLAUDE_API_KEY"],
            Provider::Gemini => &["GEMINI_API_KEY"],
            Provider::OpenAi => &["OPENAI_API_KEY"],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiConfig {
    pub provider: Provider,
    pub api_key: String,
    pub model: String,
}

impl AiConfig {
    /// Picks the provider from `AI_PROVIDER`, or the first one with a key, in
    /// the order Claude, Gemini, OpenAI. Keys come from the provider's own
    /// variable or from `AI_API_KEY`, and `AI_MODEL` overrides the model.
    /// `None` when there's no key: the AI features are off.
    pub fn from_env(env: &HashMap<String, String>) -> Option<AiConfig> {
        let get = |name: &str| {
            env.get(name)
                .map(|value| value.trim())
                .filter(|value| !value.is_empty())
        };
        let key_for = |provider: Provider| {
            provider
                .key_variables()
                .iter()
                .find_map(|name| get(name))
                .or_else(|| get("AI_API_KEY"))
                .map(str::to_string)
        };
        let provider = match get("AI_PROVIDER").map(str::to_ascii_lowercase).as_deref() {
            Some("claude" | "anthropic") => Provider::Claude,
            Some("gemini") => Provider::Gemini,
            Some("openai") => Provider::OpenAi,
            _ => [Provider::Claude, Provider::Gemini, Provider::OpenAi]
                .into_iter()
                .find(|provider| key_for(*provider).is_some())?,
        };
        Some(AiConfig {
            provider,
            api_key: key_for(provider)?,
            model: get("AI_MODEL")
                .unwrap_or(provider.default_model())
                .to_string(),
        })
    }
}

#[derive(Debug)]
pub enum AiError {
    /// The request didn't get a response.
    Network(String),
    /// The provider answered with an error status.
    Provider(u16, String),
    /// The model declined to answer.
    Refused,
    /// The answer wasn't in the expected shape.
    Unexpected(String),
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AiError::Network(message) => write!(f, "couldn't reach the AI provider: {message}"),
            AiError::Provider(status, message) => {
                write!(f, "the AI provider answered {status}: {message}")
            }
            AiError::Refused => f.write_str("the model declined to answer this request"),
            AiError::Unexpected(message) => {
                write!(f, "the AI provider's answer wasn't usable: {message}")
            }
        }
    }
}

impl std::error::Error for AiError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Review {
    pub summary: String,
    pub issues: Vec<Issue>,
    pub suggestions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Issue {
    /// `high`, `medium` or `low`.
    pub severity: String,
    /// The line the issue is on, or 0 when it isn't about one line.
    pub line: u32,
    pub message: String,
}

#[derive(Deserialize)]
struct HintAnswer {
    hint: String,
}

#[derive(Deserialize)]
struct QuestionsAnswer {
    questions: Vec<String>,
}

fn review_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "summary": {"type": "string"},
            "issues": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "severity": {"type": "string", "enum": ["high", "medium", "low"]},
                        "line": {"type": "integer"},
                        "message": {"type": "string"}
                    },
                    "required": ["severity", "line", "message"],
                    "additionalProperties": false
                }
            },
            "suggestions": {"type": "array", "items": {"type": "string"}}
        },
        "required": ["summary", "issues", "suggestions"],
        "additionalProperties": false
    })
}

fn hint_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"hint": {"type": "string"}},
        "required": ["hint"],
        "additionalProperties": false
    })
}

fn questions_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"questions": {"type": "array", "items": {"type": "string"}}},
        "required": ["questions"],
        "additionalProperties": false
    })
}

/// Cuts text to at most `limit` bytes, on a character boundary.
fn clip(text: &str, limit: usize) -> &str {
    if text.len() <= limit {
        return text;
    }
    let mut end = limit;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn context(challenge: &Challenge, code: &str) -> String {
    format!(
        "The challenge is \"{title}\" ({difficulty}), from a Rust practice repository.\n\n\
         <challenge>\n{readme}\n</challenge>\n\n\
         The learner's code:\n\n<code>\n{code}\n</code>\n",
        title = challenge.title,
        difficulty = challenge.difficulty,
        readme = clip(&challenge.readme_markdown, 12_000),
        code = clip(code, 30_000),
    )
}

pub fn review_prompt(challenge: &Challenge, code: &str) -> String {
    format!(
        "{}\nReview this code the way a senior Rust engineer reviews a colleague's pull request: correctness \
         first, then ownership and borrowing, error handling, API design, idiomatic Rust and performance. \
         Point at specific lines where you can, and explain why each issue matters. Don't rewrite the \
         whole solution. Answer in JSON: a short `summary`, a list of `issues` (each with a `severity` of \
         high, medium or low, the `line` it's on or 0, and a `message`), and a list of `suggestions`.",
        context(challenge, code)
    )
}

pub fn hint_prompt(challenge: &Challenge, code: &str, level: u8) -> String {
    let depth = match level {
        1 => {
            "a gentle nudge: point at the idea or the part of the problem to look at again, without saying how to solve it"
        }
        2 => {
            "a more specific hint: name the technique, data structure or standard library API that would help, and why"
        }
        _ => {
            "a detailed hint for the hardest remaining part: describe the approach step by step, with at most a few lines of code"
        }
    };
    format!(
        "{}\nThe learner asked for a hint. Give {depth}. Never write the full solution. If the code is \
         already correct, say so. Answer in JSON with one field, `hint`.",
        context(challenge, code)
    )
}

pub fn questions_prompt(challenge: &Challenge, code: &str) -> String {
    format!(
        "{}\nYou're interviewing the learner about this solution. Ask 3 to 5 follow-up questions an \
         interviewer would ask: about complexity, edge cases, why they chose their approach, how it \
         behaves under concurrency or with large inputs, and what they would change. Make the questions \
         specific to this code. Answer in JSON with one field, `questions`, a list of strings.",
        context(challenge, code)
    )
}

// ---------------------------------------------------------------------------
// Requests and responses, one pair per provider
// ---------------------------------------------------------------------------

pub fn claude_request(model: &str, prompt: &str, schema: &Value) -> Value {
    json!({
        "model": model,
        "max_tokens": 16000,
        "fallbacks": "default",
        "output_config": {
            "effort": "medium",
            "format": {"type": "json_schema", "schema": schema}
        },
        "messages": [{"role": "user", "content": prompt}]
    })
}

pub fn parse_claude_response(body: &Value) -> Result<String, AiError> {
    if body["stop_reason"] == "refusal" {
        return Err(AiError::Refused);
    }
    let text: String = body["content"]
        .as_array()
        .ok_or_else(|| AiError::Unexpected(String::from("no content")))?
        .iter()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect();
    if text.is_empty() {
        return Err(AiError::Unexpected(String::from("no text in the answer")));
    }
    Ok(text)
}

pub fn gemini_request(prompt: &str) -> Value {
    json!({
        "contents": [{"role": "user", "parts": [{"text": prompt}]}],
        "generationConfig": {"responseMimeType": "application/json"}
    })
}

pub fn parse_gemini_response(body: &Value) -> Result<String, AiError> {
    let candidate = &body["candidates"][0];
    if candidate["finishReason"] == "SAFETY" || body["promptFeedback"]["blockReason"].is_string() {
        return Err(AiError::Refused);
    }
    let text: String = candidate["content"]["parts"]
        .as_array()
        .ok_or_else(|| AiError::Unexpected(String::from("no candidates")))?
        .iter()
        .filter_map(|part| part["text"].as_str())
        .collect();
    if text.is_empty() {
        return Err(AiError::Unexpected(String::from("no text in the answer")));
    }
    Ok(text)
}

pub fn openai_request(model: &str, prompt: &str) -> Value {
    json!({
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
        "response_format": {"type": "json_object"}
    })
}

pub fn parse_openai_response(body: &Value) -> Result<String, AiError> {
    let message = &body["choices"][0]["message"];
    if message["refusal"].is_string() {
        return Err(AiError::Refused);
    }
    message["content"]
        .as_str()
        .filter(|text| !text.is_empty())
        .map(str::to_string)
        .ok_or_else(|| AiError::Unexpected(String::from("no message content")))
}

/// The JSON object in a model's answer, tolerating a Markdown code fence
/// around it, which some models add even when asked not to.
pub fn json_in(text: &str) -> Result<Value, AiError> {
    let trimmed = text.trim();
    let unfenced = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .and_then(|rest| rest.strip_suffix("```"))
        .unwrap_or(trimmed);
    serde_json::from_str(unfenced.trim())
        .map_err(|error| AiError::Unexpected(format!("invalid JSON: {error}")))
}

// ---------------------------------------------------------------------------
// The client
// ---------------------------------------------------------------------------

pub struct AiClient {
    pub config: AiConfig,
    http: reqwest::Client,
}

impl AiClient {
    pub fn new(config: AiConfig) -> AiClient {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(180))
            .build()
            .expect("an HTTP client with default settings");
        AiClient { config, http }
    }

    pub async fn review(&self, challenge: &Challenge, code: &str) -> Result<Review, AiError> {
        let answer = self
            .ask(&review_prompt(challenge, code), &review_schema())
            .await?;
        serde_json::from_value(answer).map_err(|error| AiError::Unexpected(error.to_string()))
    }

    pub async fn hint(
        &self,
        challenge: &Challenge,
        code: &str,
        level: u8,
    ) -> Result<String, AiError> {
        let answer = self
            .ask(&hint_prompt(challenge, code, level), &hint_schema())
            .await?;
        serde_json::from_value::<HintAnswer>(answer)
            .map(|answer| answer.hint)
            .map_err(|error| AiError::Unexpected(error.to_string()))
    }

    pub async fn questions(
        &self,
        challenge: &Challenge,
        code: &str,
    ) -> Result<Vec<String>, AiError> {
        let answer = self
            .ask(&questions_prompt(challenge, code), &questions_schema())
            .await?;
        serde_json::from_value::<QuestionsAnswer>(answer)
            .map(|answer| answer.questions)
            .map_err(|error| AiError::Unexpected(error.to_string()))
    }

    async fn ask(&self, prompt: &str, schema: &Value) -> Result<Value, AiError> {
        let AiConfig {
            provider,
            api_key,
            model,
        } = &self.config;
        let request = match provider {
            Provider::Claude => self
                .http
                .post("https://api.anthropic.com/v1/messages")
                .header("x-api-key", api_key)
                .header("anthropic-version", "2026-10-21")
                .header("anthropic-beta", "server-side-fallback-2026-07-01")
                .json(&claude_request(model, prompt, schema)),
            Provider::Gemini => self
                .http
                .post(format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"))
                .header("x-goog-api-key", api_key)
                .json(&gemini_request(prompt)),
            Provider::OpenAi => self
                .http
                .post("https://api.openai.com/v1/chat/completions")
                .bearer_auth(api_key)
                .json(&openai_request(model, prompt)),
        };
        let response = request
            .send()
            .await
            .map_err(|error| AiError::Network(error.to_string()))?;
        let status = response.status();
        let body: Value = response
            .json()
            .await
            .map_err(|error| AiError::Network(error.to_string()))?;
        if !status.is_success() {
            let message = body["error"]["message"]
                .as_str()
                .unwrap_or("no details")
                .to_string();
            return Err(AiError::Provider(status.as_u16(), message));
        }
        let text = match provider {
            Provider::Claude => parse_claude_response(&body)?,
            Provider::Gemini => parse_gemini_response(&body)?,
            Provider::OpenAi => parse_openai_response(&body)?,
        };
        json_in(&text)
    }
}
