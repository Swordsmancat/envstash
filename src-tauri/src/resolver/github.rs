use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct GithubAssetPick {
    pub name: String,
    pub download_url: String,
    pub pattern_hint: String,
}

#[derive(Debug, Deserialize)]
struct ReleaseResp {
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct SearchResp {
    #[serde(default)]
    items: Vec<SearchRepo>,
}

#[derive(Debug, Deserialize)]
struct SearchRepo {
    full_name: String,
    name: String,
    #[serde(default)]
    stargazers_count: u64,
}

pub async fn fetch_latest_windows_asset(
    client: &reqwest::Client,
    repo: &str,
    token: &str,
) -> Result<Option<GithubAssetPick>> {
    let url = format!("https://api.github.com/repos/{}/releases/latest", repo.trim());
    let mut req = client.get(&url).header("Accept", "application/vnd.github+json");
    if !token.trim().is_empty() {
        req = req.bearer_auth(token.trim());
    }
    let resp = req.send().await?;
    if !resp.status().is_success() {
        anyhow::bail!("GitHub status {}", resp.status());
    }
    let release: ReleaseResp = resp.json().await?;
    Ok(pick_best_windows_asset(&release.assets))
}

fn pick_best_windows_asset(assets: &[ReleaseAsset]) -> Option<GithubAssetPick> {
    let mut scored: Vec<(i32, &ReleaseAsset)> = Vec::new();
    for asset in assets {
        let n = asset.name.to_lowercase();
        if n.contains("macos")
            || n.contains("darwin")
            || n.contains("linux")
            || n.contains("ubuntu")
            || n.contains("android")
            || n.contains("ios")
            || n.ends_with(".dmg")
            || n.ends_with(".appimage")
            || n.ends_with(".deb")
            || n.ends_with(".rpm")
            || n.ends_with(".sha256")
            || n.ends_with(".sig")
            || n.ends_with(".asc")
            || n.ends_with(".blockmap")
        {
            continue;
        }
        let mut score = 0;
        if n.ends_with(".exe") {
            score += 40;
        } else if n.ends_with(".msi") {
            score += 35;
        } else if n.ends_with(".zip") {
            score += 25;
        } else if n.ends_with(".7z") {
            score += 20;
        } else {
            continue;
        }
        if n.contains("x64") || n.contains("amd64") || n.contains("win64") || n.contains("x86_64")
        {
            score += 30;
        }
        if n.contains("win") || n.contains("windows") {
            score += 20;
        }
        if n.contains("setup") || n.contains("installer") {
            score += 10;
        }
        if n.contains("arm64") || n.contains("aarch64") {
            score -= 25;
        }
        if n.contains("x86") && !n.contains("x86_64") {
            score -= 10;
        }
        scored.push((score, asset));
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let (_, best) = scored.into_iter().next()?;
    let ext = best.name.rsplit('.').next().unwrap_or("exe");
    let pattern_hint = if best.name.to_lowercase().contains("x64") {
        format!("*x64*.{}", ext)
    } else if best.name.to_lowercase().contains("amd64") {
        format!("*amd64*.{}", ext)
    } else {
        format!("*.{}", ext)
    };
    Some(GithubAssetPick {
        name: best.name.clone(),
        download_url: best.browser_download_url.clone(),
        pattern_hint,
    })
}

pub async fn search_matching_repo(
    client: &reqwest::Client,
    name: &str,
    publisher: &str,
    token: &str,
) -> Result<Option<String>> {
    let cleaned = crate::resolver::scoop::clean_app_name(name);
    let clean_name = cleaned
        .split('(')
        .next()
        .unwrap_or(&cleaned)
        .trim();
    if clean_name.len() < 3 {
        return Ok(None);
    }

    let queries = [
        format!("{} in:name", clean_name),
        clean_name.to_string(),
    ];

    for q in queries {
        let mut url = url::Url::parse("https://api.github.com/search/repositories")?;
        url.query_pairs_mut()
            .append_pair("q", &q)
            .append_pair("sort", "stars")
            .append_pair("per_page", "5");

        let mut req = client
            .get(url)
            .header("Accept", "application/vnd.github+json");
        if !token.trim().is_empty() {
            req = req.bearer_auth(token.trim());
        }
        let resp = req.send().await?;
        if !resp.status().is_success() {
            continue;
        }
        let data: SearchResp = resp.json().await?;
        if let Some(matched) = pick_matching_repo(&data.items, clean_name, publisher) {
            return Ok(Some(matched));
        }
    }
    Ok(None)
}

pub fn normalize_repo_key(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

fn pick_matching_repo(items: &[SearchRepo], clean_name: &str, publisher: &str) -> Option<String> {
    let target_key = normalize_repo_key(clean_name);
    let target_lower = clean_name.to_lowercase();
    let pub_lower = publisher.to_lowercase();

    for repo in items {
        let rname_lower = repo.name.to_lowercase();
        let rname_key = normalize_repo_key(&repo.name);
        let owner = repo
            .full_name
            .split('/')
            .next()
            .unwrap_or("")
            .to_lowercase();

        // Match ignoring spaces, hyphens, underscores (e.g. "AI Novel Writing Assistant" == "AI-Novel-Writing-Assistant")
        let exact = !target_key.is_empty()
            && (rname_key == target_key || rname_lower == target_lower);
        let pub_match = !pub_lower.is_empty() && pub_lower.contains(&owner) && owner.len() >= 3;
        let prefix_match = !target_key.is_empty()
            && target_key.len() >= 10
            && (rname_key.starts_with(&target_key) || target_key.starts_with(&rname_key));

        if (exact && repo.stargazers_count >= 20)
            || (pub_match && (rname_lower.contains(&target_lower) || rname_key.contains(&target_key)))
            || (prefix_match && repo.stargazers_count >= 100)
        {
            return Some(repo.full_name.clone());
        }
    }
    None
}
