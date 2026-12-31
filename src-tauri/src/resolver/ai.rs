use crate::models::{AiConfig, SoftwareItem};
use anyhow::Result;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct AiSuggestion {
    pub homepage: String,
    pub github_repo: String,
    pub winget_id: String,
    pub download_url: String,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResp {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    content: String,
}

#[derive(Debug, Deserialize)]
struct ModelsListResp {
    #[serde(default)]
    data: Vec<ModelEntry>,
}

#[derive(Debug, Deserialize)]
struct ModelEntry {
    id: String,
}

/// Fetch available model IDs from an OpenAI-compatible `/models` endpoint.
pub async fn fetch_models(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
) -> Result<Vec<String>> {
    let base = base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        anyhow::bail!("Base URL is empty");
    }
    let endpoint = if base.ends_with("/chat/completions") {
        format!("{}/models", base.trim_end_matches("/chat/completions"))
    } else if base.ends_with("/models") {
        base.to_string()
    } else {
        format!("{}/models", base)
    };

    let mut req = client.get(&endpoint);
    if !api_key.trim().is_empty() {
        req = req.bearer_auth(api_key.trim());
    }
    let resp = req.send().await?;
    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!(
            "HTTP {}: {}",
            status,
            text.chars().take(200).collect::<String>()
        );
    }

    let parsed: ModelsListResp = resp.json().await?;
    let mut ids: Vec<String> = parsed
        .data
        .into_iter()
        .map(|m| m.id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect();
    ids.sort();
    ids.dedup();
    Ok(ids)
}

pub async fn resolve_with_ai(
    client: &reqwest::Client,
    cfg: &AiConfig,
    item: &SoftwareItem,
) -> Result<AiSuggestion> {
    let base = cfg.base_url.trim().trim_end_matches('/');
    let endpoint = if base.ends_with("/chat/completions") {
        base.to_string()
    } else {
        format!("{}/chat/completions", base)
    };

    let system_prompt = "You are a Windows software locator. Given software metadata, return ONLY a strict JSON object with fields: homepage (official website URL or empty), github_repo (\"owner/repo\" or empty), winget_id (exact winget ID if known or empty), download_url (direct official Windows installer/zip URL only if certain, else empty), reason (short Chinese explanation). Do NOT fabricate URLs. If unsure, leave download_url empty and fill homepage or github_repo.";

    let user_payload = json!({
        "name": item.name,
        "kind": item.kind,
        "publisher": item.publisher,
        "version": item.version,
        "exe_name": item.exe_name,
        "existing_source_url": item.source_url,
        "zone_referrer_url": item.zone_referrer_url,
    });

    let body = json!({
        "model": cfg.model.trim(),
        "temperature": 0.1,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_payload.to_string() }
        ]
    });

    let resp = client
        .post(&endpoint)
        .bearer_auth(cfg.api_key.trim())
        .json(&body)
        .send()
        .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("HTTP {}: {}", status, text.chars().take(200).collect::<String>());
    }

    let parsed: ChatCompletionResp = resp.json().await?;
    let content = parsed
        .choices
        .first()
        .map(|c| c.message.content.as_str())
        .unwrap_or("{}");

    let json_slice = extract_json_object(content);
    let suggestion: AiSuggestion = serde_json::from_str(json_slice).unwrap_or_else(|_| AiSuggestion {
        reason: format!("AI 返回格式无法解析: {}", content.chars().take(120).collect::<String>()),
        ..Default::default()
    });
    Ok(suggestion)
}

fn extract_json_object(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(start) = trimmed.find('{') {
        if let Some(end) = trimmed.rfind('}') {
            if end > start {
                return &trimmed[start..=end];
            }
        }
    }
    trimmed
}
