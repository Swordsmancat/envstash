pub mod ai;
pub mod github;
pub mod scoop;
pub mod updater;
pub mod winget;

use crate::i18n::is_en;
use crate::models::{
    Confidence, InstallType, LocalSettings, ResolveItemResponse, SoftwareItem, UrlCheckResult,
};
use crate::scanner::registry::{extract_github_repo, is_direct_download_url};
use std::time::Duration;

pub fn build_http_client(settings: &LocalSettings) -> reqwest::Client {
    let mut builder = reqwest::Client::builder()
        .user_agent("envstash/0.1 (cross-machine environment sync)")
        .timeout(Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::limited(6));

    let proxy_url = settings.http_proxy.trim();
    if !proxy_url.is_empty() {
        if let Ok(proxy) = reqwest::Proxy::all(proxy_url) {
            builder = builder.proxy(proxy);
        }
    }

    builder.build().unwrap_or_else(|_| reqwest::Client::new())
}

pub async fn check_url_reachable(
    client: &reqwest::Client,
    url: &str,
) -> UrlCheckResult {
    let trimmed = url.trim();
    if trimmed.is_empty() || (!trimmed.starts_with("http://") && !trimmed.starts_with("https://")) {
        return UrlCheckResult {
            reachable: false,
            status: None,
            final_url: String::new(),
            message: "Invalid URL".to_string(),
        };
    }

    match client.head(trimmed).send().await {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let final_url = resp.url().to_string();
            if resp.status().is_success() || resp.status().is_redirection() {
                return UrlCheckResult {
                    reachable: true,
                    status: Some(status),
                    final_url,
                    message: format!("HEAD {}", status),
                };
            }
            if status != 405 && status != 403 {
                return UrlCheckResult {
                    reachable: false,
                    status: Some(status),
                    final_url,
                    message: format!("HTTP {}", status),
                };
            }
        }
        Err(_) => {}
    }

    match client
        .get(trimmed)
        .header("Range", "bytes=0-0")
        .send()
        .await
    {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let final_url = resp.url().to_string();
            let ok = resp.status().is_success() || status == 206 || resp.status().is_redirection();
            UrlCheckResult {
                reachable: ok,
                status: Some(status),
                final_url,
                message: format!("GET {}", status),
            }
        }
        Err(e) => UrlCheckResult {
            reachable: false,
            status: None,
            final_url: String::new(),
            message: format!("Request failed: {}", e),
        },
    }
}

pub async fn resolve_single_item(
    mut item: SoftwareItem,
    settings: &LocalSettings,
    has_winget: bool,
    allow_ai: bool,
) -> ResolveItemResponse {
    let mut logs = Vec::new();
    let en = is_en(&settings.language);
    let client = build_http_client(settings);

    // Tier 1: Local winget CLI exact match (when installed on this machine)
    if has_winget && item.winget_id.is_empty() {
        logs.push(if en { "Tier 1: Searching local winget..." } else { "Tier 1: 尝试本地 winget 搜索..." }.to_string());
        if let Some(pkg_id) = winget::search_winget_id(&item.name, &item.publisher) {
            logs.push(format!("{}{}", if en { "Matched winget package: " } else { "命中 winget 包: " }, pkg_id));
            item.winget_id = pkg_id;
            item.install_type = InstallType::Winget;
            item.confidence = Confidence::VerifiedPkg;
            return ResolveItemResponse { item, logs };
        }
    } else if !item.winget_id.is_empty() {
        logs.push(format!("{}{}", if en { "Existing winget ID: " } else { "已有 winget ID: " }, item.winget_id));
        item.install_type = InstallType::Winget;
        item.confidence = Confidence::VerifiedPkg;
        return ResolveItemResponse { item, logs };
    }

    // Tier 1.5: Electron app-update.yml local forensics (0ms, zero API cost)
    if item.github_repo.is_empty() {
        if let Some(hint) =
            updater::find_app_update_hint(&item.install_location, &item.target_dir, &item.icon_path)
        {
            if !hint.github_repo.is_empty() {
                logs.push(format!(
                    "{}{} ({})",
                    if en { "Tier 1.5: Found GitHub repo in app-update.yml: " } else { "Tier 1.5: 从 app-update.yml 提取仓库: " },
                    hint.github_repo,
                    hint.file_path
                ));
                item.github_repo = hint.github_repo;
            } else if !hint.feed_url.is_empty() && item.source_url.is_empty() {
                logs.push(format!(
                    "{}{}",
                    if en { "Tier 1.5: Found updater feed URL: " } else { "Tier 1.5: 发现更新源地址: " },
                    hint.feed_url
                ));
                item.source_url = hint.feed_url;
            }
        }
    }

    // Tier 2: Local Zone.Identifier / registry URL hints
    if !item.zone_host_url.is_empty() && is_direct_download_url(&item.zone_host_url) {
        logs.push(format!(
            "{}{}",
            if en { "Tier 2: Found local Zone.Identifier URL: " } else { "Tier 2: 发现本地 Zone.Identifier 下载源: " },
            item.zone_host_url
        ));
        if item.download_url.is_empty() {
            item.download_url = item.zone_host_url.clone();
        }
        if item.github_repo.is_empty() {
            if let Some(repo) = extract_github_repo(&item.zone_host_url)
                .or_else(|| extract_github_repo(&item.zone_referrer_url))
            {
                item.github_repo = repo;
            }
        }
    }

    // Tier 2.5: Live Scoop official buckets (Extras & Main) — free, deterministic, always up-to-date
    if item.scoop_id.is_empty() && item.github_repo.is_empty() {
        logs.push(if en { "Tier 2.5: Checking Scoop official buckets (Extras/Main)..." } else { "Tier 2.5: 查询 Scoop 官方索引 (Extras/Main)..." }.to_string());
        if let Some(found) = scoop::lookup_scoop_manifest(
            &client,
            &item.name,
            &item.exe_name,
            &settings.github_mirror,
        )
        .await
        {
            logs.push(format!(
                "{}{}",
                if en { "Matched Scoop manifest: " } else { "命中 Scoop 清单: " },
                found.scoop_id
            ));
            item.scoop_id = found.scoop_id;
            if item.source_url.is_empty() && !found.homepage.is_empty() {
                item.source_url = found.homepage;
            }
            if !found.github_repo.is_empty() {
                item.github_repo = found.github_repo;
            }
            if !found.download_url.is_empty() {
                item.download_url = found.download_url;
                item.install_type = if !item.github_repo.is_empty() {
                    InstallType::Github
                } else {
                    InstallType::DirectUrl
                };
                item.confidence = Confidence::VerifiedPkg;
                let check = check_url_reachable(&client, &item.download_url).await;
                item.url_verified = Some(check.reachable);
                item.url_status = check.status;
                logs.push(format!("{}{}", if en { "URL check: " } else { "链接校验: " }, check.message));
                return ResolveItemResponse { item, logs };
            }
        }
    }

    // Tier 2.8: Online api.winget.run fallback (works when local winget CLI is missing)
    if !has_winget && item.winget_id.is_empty() && item.github_repo.is_empty() {
        logs.push(if en { "Tier 2.8: Querying winget.run online index..." } else { "Tier 2.8: 查询 winget.run 在线包索引..." }.to_string());
        if let Some(pkg) = winget::search_winget_run_api(&client, &item.name, &item.publisher).await {
            logs.push(format!(
                "{}{} ({} / {})",
                if en { "Matched winget.run package: " } else { "命中 winget.run 包: " },
                pkg.id,
                pkg.name,
                pkg.publisher
            ));
            item.winget_id = pkg.id;
            if item.source_url.is_empty() && !pkg.homepage.is_empty() {
                item.source_url = pkg.homepage.clone();
            }
            if let Some(repo) = extract_github_repo(&pkg.homepage) {
                item.github_repo = repo;
            }
            item.install_type = InstallType::Winget;
            item.confidence = Confidence::VerifiedPkg;
            return ResolveItemResponse { item, logs };
        }
    }

    // Tier 3: GitHub repo / latest release lookup
    if item.github_repo.is_empty() {
        if let Some(repo) = extract_github_repo(&item.source_url)
            .or_else(|| extract_github_repo(&item.download_url))
        {
            item.github_repo = repo;
        }
    }

    if !item.github_repo.is_empty() {
        logs.push(format!(
            "{}{}...",
            if en { "Tier 3: Fetching GitHub Release for " } else { "Tier 3: 查询 GitHub Release: " },
            item.github_repo
        ));
        match github::fetch_latest_windows_asset(
            &client,
            &item.github_repo,
            &settings.github_token,
        )
        .await
        {
            Ok(Some(asset)) => {
                logs.push(format!("{}{}", if en { "Picked Windows asset: " } else { "找到 GitHub 资产: " }, asset.name));
                item.install_type = InstallType::Github;
                item.download_url = asset.download_url;
                item.asset_pattern = asset.pattern_hint;
                item.source_url = format!("https://github.com/{}", item.github_repo);
                item.confidence = Confidence::GithubApi;
                let check = check_url_reachable(&client, &item.download_url).await;
                item.url_verified = Some(check.reachable);
                item.url_status = check.status;
                logs.push(format!("{}{}", if en { "URL check: " } else { "链接校验: " }, check.message));
                return ResolveItemResponse { item, logs };
            }
            Ok(None) => {
                logs.push(if en { "No matching Windows installer/archive in latest release." } else { "GitHub Release 中未找到明显匹配的 Windows 安装包/压缩包" }.to_string());
            }
            Err(e) => {
                logs.push(format!("{}{}", if en { "GitHub API error: " } else { "GitHub API 请求失败: " }, e));
            }
        }
    } else if !item.name.trim().is_empty() {
        logs.push(if en { "Tier 3: Searching GitHub repositories..." } else { "Tier 3: 尝试 GitHub 仓库检索..." }.to_string());
        if let Ok(Some(repo)) =
            github::search_matching_repo(&client, &item.name, &item.publisher, &settings.github_token)
                .await
        {
            logs.push(format!("{}{}", if en { "Matched repository: " } else { "匹配到候选仓库: " }, repo));
            if let Ok(Some(asset)) =
                github::fetch_latest_windows_asset(&client, &repo, &settings.github_token).await
            {
                item.github_repo = repo.clone();
                item.install_type = InstallType::Github;
                item.download_url = asset.download_url;
                item.asset_pattern = asset.pattern_hint;
                item.source_url = format!("https://github.com/{}", repo);
                item.confidence = Confidence::GithubApi;
                let check = check_url_reachable(&client, &item.download_url).await;
                item.url_verified = Some(check.reachable);
                item.url_status = check.status;
                logs.push(format!("{}{}", if en { "URL check: " } else { "链接校验: " }, check.message));
                return ResolveItemResponse { item, logs };
            }
        }
    }

    // Keep verified Zone.Identifier direct URL if present
    if !item.download_url.is_empty() && item.confidence == Confidence::ZoneUrl {
        let check = check_url_reachable(&client, &item.download_url).await;
        item.url_verified = Some(check.reachable);
        item.url_status = check.status;
        logs.push(format!("{}{}", if en { "Kept Zone.Identifier URL, check: " } else { "保留 Zone.Identifier 直链，校验: " }, check.message));
        return ResolveItemResponse { item, logs };
    }

    // Tier 4: OpenAI-compatible AI fallback
    if allow_ai && settings.ai.enabled && !settings.ai.api_key.trim().is_empty() {
        logs.push(format!(
            "{}{}...",
            if en { "Tier 4: Falling back to AI model " } else { "Tier 4: 调用 AI 兜底检索: " },
            settings.ai.model
        ));
        match ai::resolve_with_ai(&client, &settings.ai, &item).await {
            Ok(suggestion) => {
                if !suggestion.winget_id.is_empty() {
                    item.winget_id = suggestion.winget_id;
                    item.install_type = InstallType::Winget;
                } else if !suggestion.github_repo.is_empty() {
                    item.github_repo = suggestion.github_repo.clone();
                    item.install_type = InstallType::Github;
                    if let Ok(Some(asset)) = github::fetch_latest_windows_asset(
                        &client,
                        &suggestion.github_repo,
                        &settings.github_token,
                    )
                    .await
                    {
                        item.download_url = asset.download_url;
                        item.asset_pattern = asset.pattern_hint;
                    }
                } else if !suggestion.download_url.is_empty() {
                    item.download_url = suggestion.download_url;
                    item.install_type = InstallType::DirectUrl;
                } else if !suggestion.homepage.is_empty() {
                    item.install_type = InstallType::Manual;
                }

                if !suggestion.homepage.is_empty() {
                    item.source_url = suggestion.homepage;
                }
                item.ai_reason = suggestion.reason;
                item.confidence = Confidence::AiSuggested;

                let url_to_check = if !item.download_url.is_empty() {
                    item.download_url.clone()
                } else {
                    item.source_url.clone()
                };
                if !url_to_check.is_empty() {
                    let check = check_url_reachable(&client, &url_to_check).await;
                    item.url_verified = Some(check.reachable);
                    item.url_status = check.status;
                    logs.push(format!("{}{}", if en { "AI candidate URL check: " } else { "AI 候选链接校验: " }, check.message));
                }
                return ResolveItemResponse { item, logs };
            }
            Err(e) => {
                logs.push(format!("{}{}", if en { "AI fallback error: " } else { "AI 兜底失败: " }, e));
            }
        }
    } else if allow_ai {
        logs.push(if en { "AI fallback is disabled or API key is empty." } else { "AI 兜底未启用或未填写 API Key" }.to_string());
    }

    if item.confidence == Confidence::Unresolved && !item.source_url.is_empty() {
        let check = check_url_reachable(&client, &item.source_url).await;
        item.url_verified = Some(check.reachable);
        item.url_status = check.status;
    }

    ResolveItemResponse { item, logs }
}
