use crate::i18n::tr;
use crate::models::GitStatus;
use anyhow::{bail, Result};
use std::fs;
use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

fn run_git(repo_path: Option<&Path>, args: &[&str]) -> Result<String> {
    let mut cmd = Command::new("git");
    if let Some(p) = repo_path {
        cmd.current_dir(p);
    }
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(crate::scanner::CREATE_NO_WINDOW);
    let output = cmd.output()?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        bail!("{}", if !stderr.is_empty() { stderr } else { stdout });
    }
    Ok(stdout)
}

pub fn ensure_gitignore(repo_path: &Path) -> Result<()> {
    let gi = repo_path.join(".gitignore");
    if !gi.exists() {
        let content = ".env\n.env.*\n*.pem\n*.pfx\nid_rsa\nid_ed25519\nThumbs.db\n.DS_Store\n";
        fs::write(gi, content)?;
    }
    Ok(())
}

pub fn get_status(repo_path: &str, lang: &str) -> GitStatus {
    let p = Path::new(repo_path);
    if repo_path.trim().is_empty() || !p.exists() {
        return GitStatus {
            repo_exists: false,
            is_git_repo: false,
            repo_path: repo_path.to_string(),
            message: tr(lang, "本地仓库目录尚未创建", "Local repository folder not created yet").to_string(),
            ..Default::default()
        };
    }

    if !p.join(".git").exists() {
        return GitStatus {
            repo_exists: true,
            is_git_repo: false,
            repo_path: repo_path.to_string(),
            message: tr(lang, "目录已存在，但尚未初始化 Git", "Folder exists, but Git is not initialized").to_string(),
            ..Default::default()
        };
    }

    let remote_url = run_git(Some(p), &["remote", "get-url", "origin"]).unwrap_or_default();
    let branch = run_git(Some(p), &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    let last_commit = run_git(Some(p), &["log", "-1", "--oneline"]).unwrap_or_default();
    let status_out = run_git(Some(p), &["status", "--porcelain"]).unwrap_or_default();
    let dirty_files: Vec<String> = status_out
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    GitStatus {
        repo_exists: true,
        is_git_repo: true,
        repo_path: repo_path.to_string(),
        remote_url,
        branch,
        dirty_files,
        last_commit,
        message: tr(lang, "Git 仓库正常", "Git repository healthy").to_string(),
    }
}

pub fn test_remote(remote_url: &str) -> Result<String> {
    let url = remote_url.trim();
    if url.is_empty() {
        bail!("请先填写远端 Git 仓库地址");
    }
    let out = run_git(None, &["ls-remote", "--heads", url])?;
    if out.is_empty() {
        Ok("连接成功：远端是空仓库，可直接首次推送".to_string())
    } else {
        let count = out.lines().count();
        Ok(format!("连接成功：检测到远端 {} 个分支", count))
    }
}

pub fn init_or_clone(repo_path: &str, remote_url: &str, branch: &str) -> Result<String> {
    let p = Path::new(repo_path);
    if p.join(".git").exists() {
        if !remote_url.trim().is_empty() {
            let existing = run_git(Some(p), &["remote", "get-url", "origin"]).unwrap_or_default();
            if existing.is_empty() {
                run_git(Some(p), &["remote", "add", "origin", remote_url.trim()])?;
            } else if existing != remote_url.trim() {
                run_git(Some(p), &["remote", "set-url", "origin", remote_url.trim()])?;
            }
        }
        ensure_gitignore(p)?;
        return Ok("已关联现有 Git 仓库".to_string());
    }

    if !remote_url.trim().is_empty() {
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)?;
        }
        // If directory doesn't exist or is empty, clone directly into it so existing README/commits are preserved
        let is_empty = !p.exists()
            || fs::read_dir(p)
                .map(|mut d| d.next().is_none())
                .unwrap_or(true);
        if is_empty {
            let _ = run_git(None, &["clone", remote_url.trim(), repo_path])?;
            ensure_gitignore(p)?;
            return Ok(format!("已克隆仓库到 {}", repo_path));
        }
    }

    fs::create_dir_all(p)?;
    let br = if branch.trim().is_empty() {
        "main"
    } else {
        branch.trim()
    };
    run_git(Some(p), &["init", "-b", br])?;
    if !remote_url.trim().is_empty() {
        run_git(Some(p), &["remote", "add", "origin", remote_url.trim()])?;
    }
    ensure_gitignore(p)?;
    Ok(format!("已初始化本地 Git 仓库 ({})", br))
}

pub fn pull(repo_path: &str, branch: &str) -> Result<String> {
    let p = Path::new(repo_path);
    if !p.join(".git").exists() {
        bail!("目录不是 Git 仓库，请先初始化或克隆");
    }
    let br = if branch.trim().is_empty() {
        "main"
    } else {
        branch.trim()
    };
    run_git(Some(p), &["pull", "--rebase", "origin", br])
}

pub fn commit_and_push(repo_path: &str, message: &str, branch: &str, push: bool) -> Result<String> {
    let p = Path::new(repo_path);
    if !p.join(".git").exists() {
        bail!("目录不是 Git 仓库，请先初始化或克隆");
    }
    ensure_gitignore(p)?;
    run_git(Some(p), &["add", "-A"])?;
    let status = run_git(Some(p), &["status", "--porcelain"])?;
    let br = if branch.trim().is_empty() {
        "main"
    } else {
        branch.trim()
    };

    if status.is_empty() {
        if push {
            let push_out = push_with_sync(p, br)?;
            return Ok(format!("没有新增改动，已同步推送现有提交\n{}", push_out));
        }
        return Ok("没有需要提交的改动".to_string());
    }

    let msg = if message.trim().is_empty() {
        "chore: sync environment manifest"
    } else {
        message.trim()
    };
    let commit_out = run_git(Some(p), &["commit", "-m", msg])?;
    if push {
        let push_out = push_with_sync(p, br)?;
        Ok(format!("{}\n{}", commit_out, push_out))
    } else {
        Ok(commit_out)
    }
}

/// Push to `origin <branch>`, automatically reconciling non-fast-forward or unrelated
/// initial commits (e.g. a GitHub repo initialized with README.md / .gitignore).
fn push_with_sync(repo: &Path, branch: &str) -> Result<String> {
    match run_git(Some(repo), &["push", "-u", "origin", branch]) {
        Ok(out) => Ok(out),
        Err(first_err) => {
            let msg = first_err.to_string().to_lowercase();
            let needs_sync = msg.contains("non-fast-forward")
                || msg.contains("fetch first")
                || msg.contains("rejected")
                || msg.contains("tip of your current branch is behind");
            if !needs_sync {
                return Err(first_err);
            }

            // Try rebase first for normal behind-remote cases
            if run_git(Some(repo), &["pull", "--rebase", "origin", branch]).is_ok() {
                return run_git(Some(repo), &["push", "-u", "origin", branch]);
            }
            let _ = run_git(Some(repo), &["rebase", "--abort"]);

            // Fallback: unrelated histories (e.g. local `git init` vs remote initial README.md)
            match run_git(
                Some(repo),
                &[
                    "pull",
                    "--no-rebase",
                    "--allow-unrelated-histories",
                    "--no-edit",
                    "origin",
                    branch,
                ],
            ) {
                Ok(_) => run_git(Some(repo), &["push", "-u", "origin", branch]),
                Err(merge_err) => {
                    let _ = run_git(Some(repo), &["merge", "--abort"]);
                    bail!(
                        "远端分支与本地存在冲突，请手动处理或清空远端测试库后重试：{}",
                        merge_err
                    );
                }
            }
        }
    }
}
