use crate::models::{GitSyncResult, ProjectRepo, Settings};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitStatusInfo {
    pub current_branch: String,
    pub latest_commit_hash: String,
    pub latest_commit_message: String,
    pub is_clean: bool,
    pub modified_files: Vec<String>,
    pub remote_url: Option<String>,
}

/// Expand `~` or environment variables in path string
pub fn expand_path(raw_path: &str) -> PathBuf {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return PathBuf::new();
    }

    if trimmed == "~" {
        return get_home_dir().unwrap_or_else(|| PathBuf::from("~"));
    }

    if trimmed.starts_with("~/") || trimmed.starts_with("~\\") {
        if let Some(home) = get_home_dir() {
            let without_tilde = &trimmed[2..];
            return home.join(without_tilde);
        }
    }

    PathBuf::from(trimmed)
}

fn get_home_dir() -> Option<PathBuf> {
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return Some(PathBuf::from(home));
        }
    }
    if let Ok(userprofile) = std::env::var("USERPROFILE") {
        if !userprofile.trim().is_empty() {
            return Some(PathBuf::from(userprofile));
        }
    }
    if let (Ok(drive), Ok(path)) = (std::env::var("HOMEDRIVE"), std::env::var("HOMEPATH")) {
        let full = format!("{}{}", drive, path);
        if !full.trim().is_empty() {
            return Some(PathBuf::from(full));
        }
    }
    None
}

/// Resolve SSH key path according to the spec:
/// 1. If configured in settings, expand and use it.
/// 2. If not configured, check default host paths: ~/.ssh/id_ed25519 or ~/.ssh/id_rsa.
/// 3. If neither exists, return None (prefer host ssh-agent).
pub fn resolve_ssh_key_path(configured_path: Option<&str>) -> Option<PathBuf> {
    if let Some(p) = configured_path {
        let trimmed = p.trim();
        if !trimmed.is_empty() {
            return Some(expand_path(trimmed));
        }
    }

    // Default host fallback checks
    if let Some(home) = get_home_dir() {
        let ed25519 = home.join(".ssh").join("id_ed25519");
        if ed25519.exists() {
            return Some(ed25519);
        }
        let rsa = home.join(".ssh").join("id_rsa");
        if rsa.exists() {
            return Some(rsa);
        }
        let ecdsa = home.join(".ssh").join("id_ecdsa");
        if ecdsa.exists() {
            return Some(ecdsa);
        }
    }

    None
}

/// Resolve known_hosts path if configured
pub fn resolve_known_hosts_path(configured_path: Option<&str>) -> Option<PathBuf> {
    if let Some(p) = configured_path {
        let trimmed = p.trim();
        if !trimmed.is_empty() {
            return Some(expand_path(trimmed));
        }
    }
    None
}

/// Build GIT_SSH_COMMAND adhering strictly to spec:
/// - If SSH private key path is set: Use `ssh -o IdentitiesOnly=yes -i "<path>"` (+ optional known_hosts).
/// - If no path set: Prefer host ssh-agent (no `-i`, no `IdentitiesOnly=yes`).
/// - Never log or return the private key contents.
pub fn build_git_ssh_command(
    ssh_key_path: Option<&Path>,
    known_hosts_path: Option<&Path>,
) -> String {
    let mut parts = vec![
        "ssh".to_string(),
        "-o".to_string(),
        "BatchMode=yes".to_string(),
        "-o".to_string(),
        "StrictHostKeyChecking=accept-new".to_string(),
    ];

    if let Some(kh) = known_hosts_path {
        let kh_str = kh.to_string_lossy();
        if !kh_str.trim().is_empty() {
            parts.push("-o".to_string());
            parts.push(format!("UserKnownHostsFile=\"{}\"", kh_str));
        }
    }

    if let Some(key) = ssh_key_path {
        let key_str = key.to_string_lossy();
        if !key_str.trim().is_empty() {
            parts.push("-o".to_string());
            parts.push("IdentitiesOnly=yes".to_string());
            parts.push("-i".to_string());
            parts.push(format!("\"{}\"", key_str));
        }
    }

    parts.join(" ")
}

/// Helper to get GIT_SSH_COMMAND string directly from Settings
pub fn get_git_ssh_command_from_settings(settings: &Settings) -> String {
    let key_path = resolve_ssh_key_path(settings.ssh_key_path.as_deref());
    let kh_path = resolve_known_hosts_path(settings.known_hosts_path.as_deref());
    build_git_ssh_command(key_path.as_deref(), kh_path.as_deref())
}

/// Apply GIT_SSH_COMMAND and non-interactive environment to a tokio Command
pub fn apply_git_ssh_env(cmd: &mut Command, settings: &Settings) {
    let ssh_cmd = get_git_ssh_command_from_settings(settings);
    cmd.env("GIT_SSH_COMMAND", ssh_cmd);
    cmd.env("GIT_TERMINAL_PROMPT", "0");
}

/// Check if a URL uses SSH protocol
#[allow(dead_code)]
pub fn is_ssh_url(url: &str) -> bool {
    let u = url.trim();
    u.starts_with("git@") || u.starts_with("ssh://") || (u.contains('@') && u.contains(':') && !u.starts_with("http"))
}

/// Check if a Git URL is valid (accepts GitLab SSH, generic SSH, HTTPS, HTTP, and local path)
#[allow(dead_code)]
pub fn is_valid_git_url(url: &str) -> bool {
    let u = url.trim();
    if u.is_empty() {
        return false;
    }

    // GitLab SSH: git@gitlab.com:group/repo.git or git@gitlab.example.com:group/repo.git
    if u.starts_with("git@") && u.contains(':') {
        return true;
    }

    // SSH Protocol: ssh://git@host/...
    if u.starts_with("ssh://") {
        return true;
    }

    // HTTPS / HTTP: https://gitlab.com/...
    if u.starts_with("https://") || u.starts_with("http://") {
        return true;
    }

    // Local file path
    if u.starts_with('/') || u.starts_with("./") || u.starts_with("../") || u.starts_with("file://") {
        return true;
    }

    false
}

/// Extract SSH target host/user for testing connection, e.g. "git@gitlab.com" or "git@gitlab.example.com"
pub fn extract_ssh_host(target: &str) -> String {
    let trimmed = target.trim();
    if trimmed.starts_with("git@") {
        if let Some(colon_pos) = trimmed.find(':') {
            return trimmed[..colon_pos].to_string();
        }
        return trimmed.to_string();
    }

    if trimmed.starts_with("ssh://") {
        let without_prefix = &trimmed[6..];
        let host_part = without_prefix.split('/').next().unwrap_or(without_prefix);
        return host_part.to_string();
    }

    if trimmed.is_empty() {
        "git@gitlab.com".to_string()
    } else {
        trimmed.to_string()
    }
}

pub async fn get_git_status(working_dir: &str) -> Result<GitStatusInfo, String> {
    let path = Path::new(working_dir);
    if !path.exists() {
        return Err(format!("工作目录不存在: {}", working_dir));
    }

    // Branch
    let branch_out = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(path)
        .output()
        .await
        .map_err(|e| format!("git rev-parse failed: {}", e))?;
    let branch = String::from_utf8_lossy(&branch_out.stdout).trim().to_string();

    // Latest commit hash & message
    let log_out = Command::new("git")
        .args(["log", "-1", "--format=%H%n%s"])
        .current_dir(path)
        .output()
        .await
        .map_err(|e| format!("git log failed: {}", e))?;
    let log_str = String::from_utf8_lossy(&log_out.stdout);
    let mut log_lines = log_str.lines();
    let commit_hash = log_lines.next().unwrap_or("").to_string();
    let commit_msg = log_lines.next().unwrap_or("").to_string();

    // Status / modified files
    let status_out = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(path)
        .output()
        .await
        .map_err(|e| format!("git status failed: {}", e))?;
    let status_str = String::from_utf8_lossy(&status_out.stdout);
    let mut modified_files = Vec::new();
    for line in status_str.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            modified_files.push(trimmed.to_string());
        }
    }
    let is_clean = modified_files.is_empty();

    // Remote URL
    let remote_out = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(path)
        .output()
        .await;
    let remote_url = match remote_out {
        Ok(out) if out.status.success() => {
            let u = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if u.is_empty() { None } else { Some(u) }
        }
        _ => None,
    };

    Ok(GitStatusInfo {
        current_branch: if branch.is_empty() { "main".to_string() } else { branch },
        latest_commit_hash: commit_hash,
        latest_commit_message: commit_msg,
        is_clean,
        modified_files,
        remote_url,
    })
}

/// Clone repository using SSH or HTTPS
pub async fn git_clone(
    repo_url: &str,
    target_dir: &str,
    branch: Option<&str>,
    settings: &Settings,
) -> Result<String, String> {
    let path = Path::new(target_dir);

    // If destination already has .git, perform fetch/pull instead
    if path.join(".git").exists() {
        let fetch_res = git_fetch(target_dir, Some("origin"), settings).await?;
        return Ok(format!("代码库已存在，已拉取最新变更: {}", fetch_res));
    }

    // Create parent directory if needed
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }
    }

    let mut cmd = Command::new("git");
    cmd.arg("clone");
    if let Some(b) = branch {
        if !b.trim().is_empty() {
            cmd.arg("--branch").arg(b.trim());
        }
    }
    cmd.arg(repo_url);
    cmd.arg(target_dir);

    apply_git_ssh_env(&mut cmd, settings);

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("git clone failed to execute: {}", e))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(format!("git clone 失败: {}", err.trim()));
    }

    let msg = String::from_utf8_lossy(&output.stdout).to_string();
    Ok(if msg.trim().is_empty() { format!("成功克隆代码库至 {}", target_dir) } else { msg })
}

/// Fetch repository updates over SSH/HTTPS
pub async fn git_fetch(
    working_dir: &str,
    remote: Option<&str>,
    settings: &Settings,
) -> Result<String, String> {
    let path = Path::new(working_dir);
    if !path.exists() {
        return Err(format!("工作目录不存在: {}", working_dir));
    }

    let target_remote = remote.unwrap_or("origin");
    let mut cmd = Command::new("git");
    cmd.args(["fetch", target_remote]);
    cmd.current_dir(path);
    apply_git_ssh_env(&mut cmd, settings);

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("git fetch failed to execute: {}", e))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(format!("git fetch 失败: {}", err.trim()));
    }

    let out_str = String::from_utf8_lossy(&output.stderr).to_string();
    Ok(if out_str.trim().is_empty() { "Fetch 完成 (已是最新状态)".to_string() } else { out_str })
}

/// Pull repository updates over SSH/HTTPS
pub async fn git_pull(
    working_dir: &str,
    remote: Option<&str>,
    branch: Option<&str>,
    settings: &Settings,
) -> Result<String, String> {
    let path = Path::new(working_dir);
    if !path.exists() {
        return Err(format!("工作目录不存在: {}", working_dir));
    }

    let target_remote = remote.unwrap_or("origin");
    let mut cmd = Command::new("git");
    cmd.arg("pull");
    cmd.arg(target_remote);
    if let Some(b) = branch {
        if !b.trim().is_empty() {
            cmd.arg(b.trim());
        }
    }
    cmd.current_dir(path);
    apply_git_ssh_env(&mut cmd, settings);

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("git pull failed to execute: {}", e))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(format!("git pull 失败: {}", err.trim()));
    }

    let out_str = String::from_utf8_lossy(&output.stdout).to_string();
    Ok(if out_str.trim().is_empty() { "Pull 完成 (代码已同步)".to_string() } else { out_str })
}

/// Synchronize a project repository: clone if local directory does not exist or is not a git repo, otherwise fetch & pull
pub async fn sync_repo(repo: &ProjectRepo, settings: &Settings) -> Result<GitSyncResult, String> {
    let local_path = Path::new(&repo.local_dir);

    if !local_path.exists() || !local_path.join(".git").exists() {
        // Clone
        let clone_res = git_clone(&repo.git_url, &repo.local_dir, Some(&repo.branch), settings).await;
        match clone_res {
            Ok(msg) => Ok(GitSyncResult {
                repo_id: repo.id.clone(),
                label: repo.label.clone(),
                local_dir: repo.local_dir.clone(),
                action: "cloned".to_string(),
                message: msg,
                success: true,
            }),
            Err(e) => Ok(GitSyncResult {
                repo_id: repo.id.clone(),
                label: repo.label.clone(),
                local_dir: repo.local_dir.clone(),
                action: "clone_failed".to_string(),
                message: e,
                success: false,
            }),
        }
    } else {
        // Fetch & Pull
        let pull_res = git_pull(&repo.local_dir, Some("origin"), Some(&repo.branch), settings).await;
        match pull_res {
            Ok(msg) => Ok(GitSyncResult {
                repo_id: repo.id.clone(),
                label: repo.label.clone(),
                local_dir: repo.local_dir.clone(),
                action: "pulled".to_string(),
                message: msg,
                success: true,
            }),
            Err(e) => Ok(GitSyncResult {
                repo_id: repo.id.clone(),
                label: repo.label.clone(),
                local_dir: repo.local_dir.clone(),
                action: "pull_failed".to_string(),
                message: e,
                success: false,
            }),
        }
    }
}

/// Test SSH connection to GitLab or custom host (e.g., git@gitlab.com)
pub async fn test_ssh_connection(
    target_host: &str,
    settings: &Settings,
) -> Result<(bool, String, String), String> {
    let host = extract_ssh_host(target_host);
    let key_path = resolve_ssh_key_path(settings.ssh_key_path.as_deref());
    let kh_path = resolve_known_hosts_path(settings.known_hosts_path.as_deref());
    let ssh_cmd_display = build_git_ssh_command(key_path.as_deref(), kh_path.as_deref());

    let mut cmd = Command::new("ssh");
    cmd.arg("-T");
    cmd.arg("-o").arg("BatchMode=yes");
    cmd.arg("-o").arg("StrictHostKeyChecking=accept-new");

    if let Some(ref kh) = kh_path {
        cmd.arg("-o").arg(format!("UserKnownHostsFile={}", kh.to_string_lossy()));
    }

    if let Some(ref key) = key_path {
        cmd.arg("-o").arg("IdentitiesOnly=yes");
        cmd.arg("-i").arg(key);
    }

    cmd.arg(&host);

    let output = match cmd.output().await {
        Ok(out) => out,
        Err(e) => {
            return Ok((
                false,
                format!("无法执行 ssh 命令: {}. 请确认宿主机已安装 OpenSSH client。", e),
                ssh_cmd_display,
            ));
        }
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = format!("{}\n{}", stdout.trim(), stderr.trim()).trim().to_string();

    // GitLab SSH output typically says: "Welcome to GitLab, @username!" or "PTY allocation request failed on channel 0"
    let success = combined.contains("Welcome to GitLab")
        || combined.contains("authenticated")
        || combined.contains("successfully authenticated")
        || combined.contains("PTY allocation request failed")
        || output.status.code() == Some(0)
        || output.status.code() == Some(1); // SSH -T to gitlab returns exit code 1 with Welcome message

    if success {
        let msg = if combined.contains("Welcome to GitLab") {
            combined
        } else {
            format!("SSH 认证握手成功 ({})", if combined.is_empty() { "连接正常".to_string() } else { combined })
        };
        Ok((true, msg, ssh_cmd_display))
    } else {
        let msg = if combined.is_empty() {
            "SSH 握手无响应或认证被拒绝".to_string()
        } else {
            combined
        };
        Ok((false, format!("SSH 连接未通过认证: {}", msg), ssh_cmd_display))
    }
}

#[allow(dead_code)]
pub async fn git_commit(working_dir: &str, message: &str) -> Result<String, String> {
    let path = Path::new(working_dir);
    let add_out = Command::new("git")
        .args(["add", "."])
        .current_dir(path)
        .output()
        .await
        .map_err(|e| format!("git add failed: {}", e))?;
    if !add_out.status.success() {
        return Err(String::from_utf8_lossy(&add_out.stderr).to_string());
    }

    let commit_out = Command::new("git")
        .args(["commit", "-m", message])
        .current_dir(path)
        .output()
        .await
        .map_err(|e| format!("git commit failed: {}", e))?;
    if !commit_out.status.success() {
        return Err(String::from_utf8_lossy(&commit_out.stderr).to_string());
    }

    Ok(String::from_utf8_lossy(&commit_out.stdout).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_valid_git_url() {
        assert!(is_valid_git_url("git@gitlab.com:group/repo.git"));
        assert!(is_valid_git_url("git@gitlab.example.com:group/subgroup/repo.git"));
        assert!(is_valid_git_url("ssh://git@host/group/repo.git"));
        assert!(is_valid_git_url("ssh://git@gitlab.example.com:2222/group/repo.git"));
        assert!(is_valid_git_url("https://gitlab.com/group/repo.git"));
        assert!(is_valid_git_url("https://github.com/snpyeso/vibecoding-one.git"));
        assert!(is_valid_git_url("/workspace/vibecoding-one"));
        assert!(!is_valid_git_url(""));
    }

    #[test]
    fn test_is_ssh_url() {
        assert!(is_ssh_url("git@gitlab.com:group/repo.git"));
        assert!(is_ssh_url("git@gitlab.example.com:group/repo.git"));
        assert!(is_ssh_url("ssh://git@host/group/repo.git"));
        assert!(!is_ssh_url("https://gitlab.com/group/repo.git"));
        assert!(!is_ssh_url("https://github.com/group/repo.git"));
    }

    #[test]
    fn test_extract_ssh_host() {
        assert_eq!(extract_ssh_host("git@gitlab.com:group/repo.git"), "git@gitlab.com");
        assert_eq!(extract_ssh_host("git@gitlab.example.com:group/sub/repo.git"), "git@gitlab.example.com");
        assert_eq!(extract_ssh_host("ssh://git@gitlab.com/group/repo.git"), "git@gitlab.com");
        assert_eq!(extract_ssh_host(""), "git@gitlab.com");
    }

    #[test]
    fn test_build_git_ssh_command_with_identities_only() {
        let key = Path::new("/home/user/.ssh/id_ed25519");
        let kh = Path::new("/home/user/.ssh/known_hosts");
        let cmd = build_git_ssh_command(Some(key), Some(kh));

        assert!(cmd.contains("IdentitiesOnly=yes"), "Must include IdentitiesOnly=yes when key path is specified");
        assert!(cmd.contains("-i \"/home/user/.ssh/id_ed25519\""));
        assert!(cmd.contains("UserKnownHostsFile=\"/home/user/.ssh/known_hosts\""));
        assert!(cmd.contains("BatchMode=yes"));
    }

    #[test]
    fn test_build_git_ssh_command_without_key_prefers_ssh_agent() {
        let cmd = build_git_ssh_command(None, None);

        // When no path is set, prefer host ssh-agent: do NOT set IdentitiesOnly=yes and do NOT pass -i
        assert!(!cmd.contains("IdentitiesOnly=yes"));
        assert!(!cmd.contains("-i"));
        assert!(cmd.contains("BatchMode=yes"));
    }
}
