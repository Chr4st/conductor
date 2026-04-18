use anyhow::{anyhow, Context};
use serde::Serialize;
use std::path::Path;
use tokio::process::Command;

#[derive(Debug, Clone, Serialize)]
pub struct PrResult {
    pub url: String,
    pub number: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct RepoInfo {
    pub full_name: String,
    pub description: String,
    pub url: String,
}

pub async fn create_pr(
    repo: &Path,
    title: &str,
    body: &str,
) -> anyhow::Result<PrResult> {
    let output = Command::new("gh")
        .args(["pr", "create", "--title", title, "--body", body])
        .current_dir(repo)
        .output()
        .await
        .context("gh pr create failed")?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("gh pr create: {err}"));
    }

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let number = url
        .rsplit('/')
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    Ok(PrResult { url, number })
}

pub async fn list_repos() -> anyhow::Result<Vec<RepoInfo>> {
    let output = Command::new("gh")
        .args([
            "repo",
            "list",
            "--json",
            "nameWithOwner,description,url",
            "--limit",
            "30",
        ])
        .output()
        .await
        .context("gh repo list failed")?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("gh repo list: {err}"));
    }

    let parsed: Vec<serde_json::Value> =
        serde_json::from_slice(&output.stdout).context("failed to parse gh output")?;

    let repos = parsed
        .into_iter()
        .map(|v| RepoInfo {
            full_name: v["nameWithOwner"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            description: v["description"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            url: v["url"].as_str().unwrap_or("").to_string(),
        })
        .collect();

    Ok(repos)
}

pub async fn is_available() -> bool {
    Command::new("gh")
        .args(["auth", "status"])
        .output()
        .await
        .is_ok_and(|o| o.status.success())
}
