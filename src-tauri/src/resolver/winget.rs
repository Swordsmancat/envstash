use crate::resolver::scoop::clean_app_name;
use serde::Deserialize;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[derive(Debug, Clone)]
pub struct WingetOnlineMatch {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub homepage: String,
}

#[derive(Debug, Deserialize)]
struct WingetRunResp {
    #[serde(rename = "Packages", default)]
    packages: Vec<WingetRunPkg>,
}

#[derive(Debug, Deserialize)]
struct WingetRunPkg {
    #[serde(rename = "Id", default)]
    id: String,
    #[serde(rename = "Latest", default)]
    latest: WingetRunLatest,
}

#[derive(Debug, Deserialize, Default)]
struct WingetRunLatest {
    #[serde(rename = "Name", default)]
    name: String,
    #[serde(rename = "Publisher", default)]
    publisher: String,
    #[serde(rename = "Homepage", default)]
    homepage: String,
}

pub fn search_winget_id(name: &str, publisher: &str) -> Option<String> {
    let query = clean_app_name(name);
    if query.is_empty() {
        return None;
    }
    let mut cmd = Command::new("winget");
    cmd.args([
        "search",
        "--name",
        &query,
        "--accept-source-agreements",
        "-n",
        "5",
    ]);
    #[cfg(windows)]
    cmd.creation_flags(crate::scanner::CREATE_NO_WINDOW);

    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let lower_name = query.to_lowercase();
    let lower_pub = publisher.to_lowercase();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('-')
            || trimmed.starts_with("Name ")
            || trimmed.starts_with("名称")
        {
            continue;
        }
        let cols: Vec<&str> = trimmed
            .split("  ")
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
            .collect();
        if cols.len() >= 2 {
            let candidate_name = cols[0].to_lowercase();
            let candidate_id = cols[1].to_string();
            if candidate_id.contains('.')
                && (candidate_name == lower_name || candidate_name.contains(&lower_name))
            {
                if lower_pub.is_empty()
                    || candidate_id
                        .to_lowercase()
                        .contains(lower_pub.split_whitespace().next().unwrap_or(""))
                    || candidate_name == lower_name
                {
                    return Some(candidate_id);
                }
            }
        }
    }
    None
}

/// Online fallback via api.winget.run (works even when local winget CLI is not installed).
/// Uses strict exact-name or publisher+name matching to avoid false positives.
pub async fn search_winget_run_api(
    client: &reqwest::Client,
    name: &str,
    publisher: &str,
) -> Option<WingetOnlineMatch> {
    let query = clean_app_name(name);
    if query.len() < 2 {
        return None;
    }
    let mut url = url::Url::parse("https://api.winget.run/v2/packages").ok()?;
    url.query_pairs_mut().append_pair("query", &query);

    let resp = client.get(url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let data: WingetRunResp = resp.json().await.ok()?;
    let target_name = query.to_lowercase();
    let target_compact: String = target_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let target_pub = publisher.trim().to_lowercase();
    let pub_first = target_pub.split_whitespace().next().unwrap_or("");

    let mut best: Option<(i32, WingetRunPkg)> = None;
    for pkg in data.packages {
        let cand_name = pkg.latest.name.trim().to_lowercase();
        let cand_compact: String = cand_name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        let cand_pub = pkg.latest.publisher.trim().to_lowercase();

        let exact_name = cand_name == target_name
            || (!target_compact.is_empty() && cand_compact == target_compact);
        let pub_match = !pub_first.is_empty()
            && pub_first.len() >= 3
            && (cand_pub.contains(pub_first) || pkg.id.to_lowercase().contains(pub_first));

        // Strict filter: require exact name match OR (name prefix/contains AND publisher match)
        let score = if exact_name && pub_match {
            100
        } else if exact_name {
            80
        } else if pub_match && cand_name.contains(&target_name) {
            60
        } else {
            continue;
        };

        if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
            best = Some((score, pkg));
        }
    }

    let (_, pkg) = best?;
    Some(WingetOnlineMatch {
        id: pkg.id,
        name: pkg.latest.name,
        publisher: pkg.latest.publisher,
        homepage: pkg.latest.homepage,
    })
}
