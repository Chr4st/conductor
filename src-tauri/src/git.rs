use anyhow::{anyhow, Context};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tokio::process::Command;

#[derive(Debug, Clone, Serialize)]
pub struct FileEntry {
    pub path: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GitStatusEntry {
    pub path: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GitInfo {
    pub branch: String,
    pub changed_files: Vec<GitStatusEntry>,
    pub ahead: u32,
    pub behind: u32,
}

pub async fn clone_repo(url: &str, dest: &Path) -> anyhow::Result<PathBuf> {
    let output = Command::new("git")
        .args(["clone", url])
        .arg(dest)
        .output()
        .await
        .context("git clone failed")?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("git clone error: {err}"));
    }

    Ok(dest.to_path_buf())
}

pub async fn status(repo: &Path) -> anyhow::Result<GitInfo> {
    let branch = run_git(repo, &["branch", "--show-current"]).await?;

    let status_out = run_git(repo, &["status", "--porcelain"]).await?;
    let changed_files: Vec<GitStatusEntry> = status_out
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (code, path) = l.split_at(3.min(l.len()));
            GitStatusEntry {
                status: code.trim().to_string(),
                path: path.trim().to_string(),
            }
        })
        .collect();

    let counts = run_git(repo, &["rev-list", "--left-right", "--count", "HEAD...@{u}"])
        .await
        .unwrap_or_else(|_| "0\t0".into());
    let parts: Vec<&str> = counts.split('\t').collect();
    let ahead = parts.first().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    let behind = parts.get(1).and_then(|s| s.trim().parse().ok()).unwrap_or(0);

    Ok(GitInfo {
        branch: branch.trim().to_string(),
        changed_files,
        ahead,
        behind,
    })
}

pub async fn diff(repo: &Path) -> anyhow::Result<String> {
    run_git(repo, &["diff"]).await
}

pub async fn create_branch(repo: &Path, name: &str) -> anyhow::Result<()> {
    run_git(repo, &["checkout", "-b", name]).await?;
    Ok(())
}

pub async fn commit(repo: &Path, message: &str) -> anyhow::Result<String> {
    run_git(repo, &["add", "-A"]).await?;
    run_git(repo, &["commit", "-m", message]).await
}

pub async fn push(repo: &Path) -> anyhow::Result<String> {
    let branch = run_git(repo, &["branch", "--show-current"]).await?;
    let branch = branch.trim();
    run_git(repo, &["push", "-u", "origin", branch]).await
}

pub async fn list_files(dir: &Path, max_depth: u32) -> anyhow::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();
    collect_entries(dir, dir, max_depth, 0, &mut entries)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

fn collect_entries(
    root: &Path,
    dir: &Path,
    max_depth: u32,
    depth: u32,
    out: &mut Vec<FileEntry>,
) -> anyhow::Result<()> {
    if depth > max_depth {
        return Ok(());
    }

    let read = std::fs::read_dir(dir).context("failed to read directory")?;

    for entry in read.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        if name.starts_with('.') || name == "node_modules" || name == "target" {
            continue;
        }

        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();

        let is_dir = path.is_dir();
        out.push(FileEntry {
            path: rel.clone(),
            is_dir,
        });

        if is_dir {
            collect_entries(root, &path, max_depth, depth + 1, out)?;
        }
    }

    Ok(())
}

pub async fn read_file(path: &Path) -> anyhow::Result<String> {
    let content = tokio::fs::read_to_string(path)
        .await
        .context("failed to read file")?;
    Ok(content)
}

async fn run_git(repo: &Path, args: &[&str]) -> anyhow::Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .await
        .context("git command failed")?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("git {}: {err}", args.first().unwrap_or(&"")));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
