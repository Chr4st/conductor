use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source: SkillSource,
    pub kind: SkillKind,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SkillSource {
    User,
    Plugin,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SkillKind {
    Command,
    Skill,
    Agent,
}

pub fn discover_all() -> Vec<SkillInfo> {
    let home = match dirs_or_home() {
        Some(h) => h,
        None => return Vec::new(),
    };

    let claude_dir = home.join(".claude");
    let mut results = Vec::new();

    scan_commands(&claude_dir.join("commands"), SkillSource::User, &mut results);
    scan_skills(&claude_dir.join("skills"), SkillSource::User, &mut results);
    scan_agents(&claude_dir.join("agents"), &mut results);
    scan_plugin_cache(&claude_dir.join("plugins").join("cache"), &mut results);

    results
}

fn scan_commands(dir: &Path, source: SkillSource, out: &mut Vec<SkillInfo>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let (name, desc) = parse_frontmatter(&path);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        out.push(SkillInfo {
            id: format!("cmd:{stem}"),
            name: name.unwrap_or_else(|| stem.to_string()),
            description: desc.unwrap_or_default(),
            source: source.clone(),
            kind: SkillKind::Command,
            path: path.display().to_string(),
        });
    }
}

fn scan_skills(dir: &Path, source: SkillSource, out: &mut Vec<SkillInfo>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let skill_dir = entry.path();
        if !skill_dir.is_dir() {
            continue;
        }
        let skill_file = skill_dir.join("SKILL.md");
        if !skill_file.exists() {
            continue;
        }
        let (name, desc) = parse_frontmatter(&skill_file);
        let stem = skill_dir
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        out.push(SkillInfo {
            id: format!("skill:{stem}"),
            name: name.unwrap_or_else(|| stem.to_string()),
            description: desc.unwrap_or_default(),
            source: source.clone(),
            kind: SkillKind::Skill,
            path: skill_file.display().to_string(),
        });
    }
}

fn scan_agents(dir: &Path, out: &mut Vec<SkillInfo>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let (name, desc) = parse_frontmatter(&path);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        out.push(SkillInfo {
            id: format!("agent:{stem}"),
            name: name.unwrap_or_else(|| stem.to_string()),
            description: desc.unwrap_or_default(),
            source: SkillSource::User,
            kind: SkillKind::Agent,
            path: path.display().to_string(),
        });
    }
}

fn scan_plugin_cache(dir: &Path, out: &mut Vec<SkillInfo>) {
    let orgs = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for org in orgs.flatten() {
        let plugins = match std::fs::read_dir(org.path()) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for plugin in plugins.flatten() {
            let pdir = plugin.path();
            scan_commands(
                &pdir.join("commands"),
                SkillSource::Plugin,
                out,
            );
            scan_skills(
                &pdir.join("skills"),
                SkillSource::Plugin,
                out,
            );
        }
    }
}

fn parse_frontmatter(path: &Path) -> (Option<String>, Option<String>) {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return (None, None),
    };

    if !content.starts_with("---") {
        return (None, None);
    }

    let rest = &content[3..];
    let end = match rest.find("---") {
        Some(i) => i,
        None => return (None, None),
    };

    let frontmatter = &rest[..end];
    let mut name = None;
    let mut desc = None;

    for line in frontmatter.lines() {
        let line = line.trim();
        if let Some(val) = line.strip_prefix("name:") {
            name = Some(val.trim().trim_matches('"').to_string());
        } else if let Some(val) = line.strip_prefix("description:") {
            desc = Some(val.trim().trim_matches('"').to_string());
        }
    }

    (name, desc)
}

fn dirs_or_home() -> Option<PathBuf> {
    std::env::var("HOME").ok().map(PathBuf::from)
}
