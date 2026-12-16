//! Draft repository-local guidance. Keep private research out of generated files.
use crate::error::{AppError, Result};
use crate::project_files::GUIDES;
use crate::session::{ir::RoleIR, search};
use regex::Regex;
use serde::Serialize;
use std::{fs, io::Write, path::Path, process::Command};

const DRAFT: &str = "Draft. Replace the questions with verified decisions and remove this line.";
const AGENTS: &str = "AGENTS.md";

fn root(path: &Path) -> Result<std::path::PathBuf> {
    let path = path.canonicalize()?;
    if !path.is_dir() {
        return Err(AppError::Other("Expected a project directory".into()));
    }
    Ok(path)
}

fn read(root: &Path, name: &str) -> Result<Option<String>> {
    let path = root.join(name);
    match path.symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
        Ok(m) if m.is_file() => Ok(Some(fs::read_to_string(path)?)),
        // `AGENTS.md -> CLAUDE.md` is a common layout. Follow a link only when
        // it resolves to a regular file inside the project.
        Ok(m) if m.is_symlink() => match path.canonicalize() {
            Ok(target) if target.starts_with(root) && target.is_file() => {
                Ok(Some(fs::read_to_string(target)?))
            }
            _ => Err(AppError::Other(format!(
                "{name} is a symlink that must resolve to a regular file inside the project"
            ))),
        },
        Ok(_) => Err(AppError::Other(format!("{name} must be a regular file"))),
    }
}

// Only these known paths can enter Markdown. No transcript, local path, Git
// subject, README text or untrusted filename is copied into the repository.
fn template(name: &str) -> (&'static str, &'static str, &'static [&'static str]) {
    match name {
        "PRODUCT.md" => (
            "Product",
            "Who needs this project and what are they trying to finish?\n\nHow do they know it worked? Which goals are outside the project's scope?",
            &[
                "README.md",
                "docs/README.md",
                "docs/product.md",
                "docs/reference/workspace-principles.md",
                "examples",
            ],
        ),
        "DESIGN.md" => (
            "Design",
            "What is the main interaction? Which behaviors must stay consistent across entry points?\n\nHow do people recognize pending work, handle failure and verify recovery?",
            &[
                "docs/design.md",
                "docs/reference/design-requirements.md",
                "docs/guides",
                "showcase",
                "examples",
                "tests",
                "README.md",
            ],
        ),
        "ARCHITECTURE.md" => (
            "Architecture",
            "Follow a request from entry point to result. Which component owns each step?\n\nWhich constraints must hold? Which checks verify them?",
            &[
                "docs/architecture/overview.md",
                "docs/architecture",
                "docs/adrs",
                "Cargo.toml",
                "package.json",
                "go.mod",
                "pyproject.toml",
                "src",
                "crates",
                "apps",
                "packages",
                "internal",
                "tests",
                "Makefile",
                "Justfile",
                ".github/workflows/ci.yml",
            ],
        ),
        _ => unreachable!("only called for GUIDES"),
    }
}

fn draft(root: &Path, file: &str) -> String {
    let (heading, questions, sources) = template(file);
    let mut text = format!("# {heading}\n\n{DRAFT}\n\n{questions}\n");
    let mut first = true;
    for source in sources {
        if root
            .join(source)
            .canonicalize()
            .is_ok_and(|p| p.starts_with(root))
        {
            if first {
                text.push_str("\n## Evidence to review\n\n");
                first = false;
            }
            text.push_str(&format!("- [{source}]({source})\n"));
        }
    }
    text
}

fn links(text: &str) -> Vec<&str> {
    // Inline repository links. Ignore anchors, URLs and absolute paths.
    let pattern = Regex::new(r"\]\(([^\s)#?]+)(?:[?#][^)]*)?\)").unwrap();
    pattern
        .captures_iter(text)
        .map(|c| c.get(1).unwrap().as_str())
        .filter(|s| !s.starts_with('/') && !s.contains(':'))
        .map(|s| s.strip_prefix("./").unwrap_or(s))
        .collect()
}

fn instructions(current: &str) -> String {
    let linked = links(current);
    let mut text = String::new();
    for (name, purpose) in GUIDES.into_iter().zip([
        "goals and scope",
        "user-facing behavior",
        "implementation and verification",
    ]) {
        if !linked.contains(&name) {
            text.push_str(&format!("- Read [{name}]({name}) for {purpose}.\n"));
        }
    }
    text
}

#[derive(Serialize)]
struct Reference {
    tool: String,
    id: String,
    message: usize,
}

fn references(root: &Path, topic: &str) -> Result<Vec<Reference>> {
    let query = search::SearchQuery {
        text: Some(topic.to_owned()),
        roles: vec![RoleIR::User],
        limit: 5,
        hits_per_session: 1,
        ..Default::default()
    };
    let report = search::search_scoped(&query, false, |meta| {
        meta.cwd.as_deref().is_some_and(|cwd| {
            let dir = Path::new(cwd);
            dir.is_absolute() && dir.canonicalize().is_ok_and(|p| p.starts_with(root))
        })
    })?;
    Ok(report
        .results
        .into_iter()
        .filter_map(|r| {
            Some(Reference {
                message: r.matches.first()?.index,
                tool: r.tool,
                id: r.id,
            })
        })
        .collect())
}

#[derive(Serialize)]
struct Draft {
    file: &'static str,
    content: String,
}

pub fn init(path: &Path, dry_run: bool, sessions: Option<&str>, json: bool) -> Result<()> {
    let root = root(path)?;
    let mut drafts = vec![];
    let mut preserved = vec![];
    for file in GUIDES {
        if read(&root, file)?.is_some() {
            preserved.push(file);
        } else {
            drafts.push(Draft {
                file,
                content: draft(&root, file),
            });
        }
    }
    let mut suggested_links = String::new();
    if let Some(current) = read(&root, AGENTS)? {
        preserved.push(AGENTS);
        suggested_links = instructions(&current);
    } else {
        drafts.push(Draft {
            file: AGENTS,
            content: format!("# Project guidance\n\n{}", instructions("")),
        });
    }
    let references = sessions
        .map(|topic| references(&root, topic))
        .transpose()?
        .unwrap_or_default();
    let mut commits = Vec::new();
    if root.join(".git").exists()
        && let Ok(output) = Command::new("git")
            .current_dir(&root)
            .args(["log", "-5", "--format=%H", "--no-show-signature"])
            .output()
        && output.status.success()
    {
        commits = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|s| s.len() >= 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(String::from)
            .collect();
    }
    if !dry_run {
        for d in &drafts {
            fs::File::create_new(root.join(d.file))?.write_all(d.content.as_bytes())?;
        }
    }
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "dry_run": dry_run, "drafts": drafts, "preserved": preserved, "suggested_links": suggested_links,
                "recent_commits": commits, "session_references": references,
            }))?
        );
    } else {
        for d in drafts {
            if dry_run {
                println!("Would create {}\n\n{}", d.file, d.content);
            } else {
                println!("Created {}", d.file);
            }
        }
        for file in preserved {
            println!("Kept {file}");
        }
        if !suggested_links.is_empty() {
            println!("Suggested additions to AGENTS.md\n{suggested_links}");
        }
        if !commits.is_empty() {
            println!(
                "Recent commits to review: {}",
                commits
                    .iter()
                    .map(|s| &s[..10])
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
        for r in references {
            println!(
                "Session {} {} · message {}",
                r.tool.escape_default(),
                r.id.escape_default(),
                r.message
            );
        }
    }
    Ok(())
}

pub fn check(path: &Path, json: bool) -> Result<bool> {
    let root = root(path)?;
    let mut issues = Vec::new();
    for file in GUIDES.into_iter().chain([AGENTS]) {
        let text = match read(&root, file) {
            Ok(Some(text)) => text,
            Ok(None) => {
                issues.push(format!("Missing {file}"));
                continue;
            }
            Err(e) => {
                issues.push(format!("Cannot read {file}: {e}"));
                continue;
            }
        };
        if text.contains(DRAFT)
            || (file != AGENTS
                && template(file)
                    .1
                    .split("\n\n")
                    .any(|part| text.contains(part)))
            || !text
                .lines()
                .any(|l| !l.trim().is_empty() && !l.trim().starts_with('#'))
        {
            issues.push(format!("{file} needs verified content"));
        }
        let targets = links(&text);
        if file == AGENTS {
            for guide in GUIDES {
                if !targets.contains(&guide) {
                    issues.push(format!("Link {guide} from {AGENTS}"));
                }
            }
        }
        for target in targets {
            if !root
                .join(target)
                .canonicalize()
                .is_ok_and(|p| p.starts_with(&root))
            {
                issues.push(format!(
                    "{file} has a missing or external local target: {target}"
                ));
            }
        }
    }
    let ok = issues.is_empty();
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({"ok": ok, "issues": issues}))?
        );
    } else if ok {
        println!("Project guidance checks passed.");
    } else {
        for issue in issues {
            println!("{}", issue.escape_default());
        }
    }
    Ok(ok)
}
