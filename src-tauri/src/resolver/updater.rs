use crate::paths::expand_path;
use crate::scanner::registry::extract_github_repo;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct UpdaterHint {
    pub github_repo: String,
    pub feed_url: String,
    pub file_path: String,
}

/// Inspect Electron `resources/app-update.yml` inside an app's install location.
/// Returns deterministic GitHub `owner/repo` or update feed URL when present.
pub fn find_app_update_hint(
    install_location: &str,
    target_dir: &str,
    icon_path: &str,
) -> Option<UpdaterHint> {
    let mut base_dirs: Vec<PathBuf> = Vec::new();
    for raw in [install_location, target_dir, icon_path] {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let p = expand_path(trimmed);
        if p.is_file() {
            if let Some(parent) = p.parent() {
                base_dirs.push(parent.to_path_buf());
            }
        } else if p.is_dir() {
            base_dirs.push(p);
        }
    }

    for dir in base_dirs {
        let candidates = [
            dir.join("resources").join("app-update.yml"),
            dir.join("app-update.yml"),
            dir.join("resources").join("app-update.yaml"),
        ];
        for path in candidates {
            if !path.is_file() {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                if let Some(hint) = parse_app_update_yml(&content, &path.to_string_lossy()) {
                    return Some(hint);
                }
            }
        }
    }
    None
}

pub fn parse_app_update_yml(content: &str, file_path: &str) -> Option<UpdaterHint> {
    let mut provider = String::new();
    let mut owner = String::new();
    let mut repo = String::new();
    let mut url = String::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once(':') else {
            continue;
        };
        let key = k.trim().to_lowercase();
        let val = v.trim().trim_matches('\'').trim_matches('"').to_string();
        match key.as_str() {
            "provider" => provider = val.to_lowercase(),
            "owner" => owner = val,
            "repo" => repo = val,
            "url" => url = val,
            _ => {}
        }
    }

    let github_repo = if provider == "github" && !owner.is_empty() && !repo.is_empty() {
        format!("{}/{}", owner, repo)
    } else {
        extract_github_repo(&url).unwrap_or_default()
    };

    if github_repo.is_empty() && url.is_empty() {
        return None;
    }

    Some(UpdaterHint {
        github_repo,
        feed_url: url,
        file_path: file_path.to_string(),
    })
}
