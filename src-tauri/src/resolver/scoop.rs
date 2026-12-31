use crate::scanner::registry::extract_github_repo;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct ScoopMatch {
    pub scoop_id: String,
    pub homepage: String,
    pub download_url: String,
    pub github_repo: String,
}

#[derive(Debug, Deserialize)]
struct ScoopManifest {
    #[serde(default)]
    homepage: String,
    #[serde(default)]
    url: Option<serde_json::Value>,
    #[serde(default)]
    architecture: Option<ScoopArchs>,
    #[serde(default)]
    checkver: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct ScoopArchs {
    #[serde(rename = "64bit", default)]
    bit64: Option<ScoopArchEntry>,
}

#[derive(Debug, Deserialize)]
struct ScoopArchEntry {
    #[serde(default)]
    url: Option<serde_json::Value>,
}

/// Strip version tokens, arch markers, and installer noise to produce clean Scoop bucket slug candidates.
pub fn build_slug_candidates(name: &str, exe_name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    let mut push = |raw: &str| {
        let s = raw.trim().trim_matches('-').to_lowercase();
        if s.len() >= 2 && s.len() <= 40 && seen.insert(s.clone()) {
            out.push(s);
        }
    };

    let clean_name = clean_app_name(name);
    let hyphenated = clean_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect::<String>();
    let compact = hyphenated.replace('-', "");
    let collapsed = hyphenated
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    push(&compact);
    push(&collapsed);

    // First token (e.g. "7-Zip" from "7-Zip 26.00")
    if let Some(first_word) = clean_name.split_whitespace().next() {
        let fw = first_word
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect::<String>()
            .to_lowercase();
        push(&fw);
        push(&fw.replace('-', ""));
    }

    // Exe stem fallback (e.g. "localsend_app" -> "localsend")
    if !exe_name.is_empty() {
        let stem = exe_name
            .trim_end_matches(".exe")
            .trim_end_matches(".EXE")
            .to_lowercase();
        let cleaned_stem = stem
            .replace("_app", "")
            .replace("-app", "")
            .replace("setup", "")
            .replace("installer", "")
            .trim_matches(|c: char| !c.is_ascii_alphanumeric())
            .to_string();
        push(&stem);
        push(&cleaned_stem);
        push(&cleaned_stem.replace(['-', '_'], ""));
    }

    out.truncate(5);
    out
}

pub fn clean_app_name(name: &str) -> String {
    let mut tokens = Vec::new();
    for part in name.split_whitespace() {
        let lower = part.to_lowercase();
        // Drop parenthesized tags like (x64), (64-bit), (User)
        if lower.starts_with('(') && lower.ends_with(')') {
            continue;
        }
        // Drop version tokens like 26.00, v0.15.2, 2.4.1.0, or standalone v2/v3
        let stripped = lower.trim_start_matches('v');
        let is_dotted_ver = !stripped.is_empty()
            && stripped.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
            && stripped.contains('.');
        let is_short_major_v = lower.starts_with('v')
            && stripped.len() <= 2
            && !stripped.is_empty()
            && stripped.chars().all(|c| c.is_ascii_digit());
        if is_dotted_ver || is_short_major_v {
            continue;
        }
        if ["x64", "x86", "amd64", "arm64", "win64", "64-bit", "32-bit", "setup", "installer", "portable", "version"]
            .contains(&lower.as_str())
        {
            continue;
        }
        tokens.push(part);
    }
    if tokens.is_empty() {
        name.trim().to_string()
    } else {
        tokens.join(" ")
    }
}

fn first_url_value(val: &Option<serde_json::Value>) -> String {
    match val {
        Some(serde_json::Value::String(s)) => s.trim().to_string(),
        Some(serde_json::Value::Array(arr)) => arr
            .iter()
            .find_map(|v| v.as_str().map(|s| s.trim().to_string()))
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn extract_checkver_github(val: &Option<serde_json::Value>) -> String {
    let Some(v) = val else {
        return String::new();
    };
    if let Some(obj) = v.as_object() {
        if let Some(gh) = obj.get("github").and_then(|g| g.as_str()) {
            return extract_github_repo(gh).unwrap_or_default();
        }
    }
    String::new()
}

pub async fn lookup_scoop_manifest(
    client: &reqwest::Client,
    name: &str,
    exe_name: &str,
    github_mirror: &str,
) -> Option<ScoopMatch> {
    let slugs = build_slug_candidates(name, exe_name);
    let buckets = [
        ("extras", "https://raw.githubusercontent.com/ScoopInstaller/Extras/master/bucket"),
        ("main", "https://raw.githubusercontent.com/ScoopInstaller/Main/master/bucket"),
    ];

    let mirror = github_mirror.trim();
    for slug in slugs {
        for (bucket, base) in buckets {
            let raw_url = format!("{}/{}.json", base, slug);
            let url = if !mirror.is_empty() {
                let prefix = if mirror.ends_with('/') {
                    mirror.to_string()
                } else {
                    format!("{}/", mirror)
                };
                format!("{}{}", prefix, raw_url)
            } else {
                raw_url
            };

            let Ok(resp) = client.get(&url).send().await else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            let Ok(manifest) = resp.json::<ScoopManifest>().await else {
                continue;
            };

            let arch_url = manifest
                .architecture
                .and_then(|a| a.bit64)
                .map(|b| first_url_value(&b.url))
                .unwrap_or_default();
            let top_url = first_url_value(&manifest.url);
            let download_url = if !arch_url.is_empty() { arch_url } else { top_url };

            // Strip Scoop fragment suffixes like "#/dl.7z"
            let clean_dl = download_url
                .split('#')
                .next()
                .unwrap_or(&download_url)
                .trim()
                .to_string();

            let github_repo = {
                let cv = extract_checkver_github(&manifest.checkver);
                if !cv.is_empty() {
                    cv
                } else {
                    extract_github_repo(&clean_dl)
                        .or_else(|| extract_github_repo(&manifest.homepage))
                        .unwrap_or_default()
                }
            };

            return Some(ScoopMatch {
                scoop_id: format!("{}/{}", bucket, slug),
                homepage: manifest.homepage.trim().to_string(),
                download_url: clean_dl,
                github_repo,
            });
        }
    }
    None
}
