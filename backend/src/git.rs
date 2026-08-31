use serde::{Deserialize, Serialize};
use std::path::Path;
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
