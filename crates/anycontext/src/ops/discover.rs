use std::path::{Path, PathBuf};

use console::style;

use crate::config;
use crate::error::{AppError, Result};
use crate::frontmatter;
use crate::inventory::{
    self, Config, DiscoveredResource, DiscoveryLocation, SourceType, TrackedKind, TrackedResource,
    hash_resource,
};
use crate::ir::ResourceKind;
use crate::ops::link;
use crate::ops::manage::{copy_dir, resolve_tool_slugs};
use crate::ops::memory;
use crate::project_files;
use crate::tools::{self, CodingTool};

/// Refresh the discovery cache. Pass `broad_root` for a broad scan from a root directory.
/// Pass `extra_paths` for targeted scans that bypass SKIP_DIRS.
pub fn refresh_cache_with_root(
    cfg: &mut Config,
    broad_root: Option<&Path>,
    extra_paths: &[PathBuf],
) -> Result<()> {
    let discovered = discover_unmanaged(cfg, broad_root, extra_paths)?;
    cfg.discovered = discovered;
    cfg.last_scan = Some(chrono::Utc::now().to_rfc3339());
    Ok(())
}

/// Discover all unmanaged resources. Pass 1 scans known tool dirs, pass 2 (if `broad_root` set)
/// walks from a root directory looking for SKILL.md and agent .md files anywhere.
/// Pass 3 (if `extra_paths` non-empty) does targeted scans without SKIP_DIRS filtering.
fn discover_unmanaged(
    lockfile: &Config,
    broad_root: Option<&Path>,
    extra_paths: &[PathBuf],
) -> Result<Vec<DiscoveredResource>> {
    let installed = tools::installed_tools();
    let mut found: Vec<DiscoveredResource> = Vec::new();

    // Pass 1: known tool directories
    for tool in &installed {
        if let Some(skills_dir) = tool.skills_dir()
            && skills_dir.exists()
        {
            scan_skills_dir(&skills_dir, tool.as_ref(), lockfile, &mut found)?;
        }

        if let Some(agents_dir) = tool.agents_dir()
            && agents_dir.exists()
        {
            scan_agents_dir(&agents_dir, tool.as_ref(), lockfile, &mut found)?;
        }
    }

    // Also check shared store for untracked items
    scan_shared_store(lockfile, &mut found)?;

    // Scan project roots for configs and llms.txt
    scan_project_configs(lockfile, &mut found);

    // Scan memory files
    scan_memory_files(lockfile, &mut found);

    // Scan canonical plan store
    scan_plans_dir(lockfile, &mut found);

    // Pass 2: broad scan from root (if requested)
    if let Some(root) = broad_root {
        broad_scan(root, lockfile, &mut found)?;
    }

    // Pass 3: targeted scan of user-specified paths (bypasses SKIP_DIRS)
    if !extra_paths.is_empty() {
        targeted_scan(extra_paths, lockfile, &mut found)?;
    }

    Ok(found)
}

/// Directories to skip during broad scan.
const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    ".cache",
    ".cargo",
    ".rustup",
    "Library",
    ".Trash",
    ".npm",
    ".local",
    "venv",
    ".venv",
    "__pycache__",
    ".tox",
    "dist",
    "build",
    ".next",
];

/// Check whether a file has valid agent frontmatter (YAML with `name` + `description` fields).
pub fn has_valid_agent_frontmatter(path: &Path) -> bool {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return false,
    };
    let parsed = match frontmatter::parse(&content) {
        Ok(p) => p,
        Err(_) => return false,
    };
    let fm: serde_yaml_ng::Value = match serde_yaml_ng::from_str(&parsed.frontmatter) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let Some(map) = fm.as_mapping() else {
        return false;
    };
    map.contains_key(serde_yaml_ng::Value::String("name".into()))
        && map.contains_key(serde_yaml_ng::Value::String("description".into()))
}

/// Scan entries inside a directory during broad/targeted scan, discovering both
/// SKILL.md files and agent `.md` files inside `agents/` directories.
fn scan_walk_entry(entry: &walkdir::DirEntry, cfg: &Config, found: &mut Vec<DiscoveredResource>) {
    let path = entry.path();

    // Look for SKILL.md → parent is a skill directory
    if entry.file_name() == "SKILL.md" && path.is_file() {
        let skill_dir = match path.parent() {
            Some(d) => d,
            None => return,
        };
        if skill_dir.is_symlink() {
            return;
        }
        let name = skill_dir.file_name().unwrap().to_string_lossy().to_string();
        if cfg.find(&name, TrackedKind::Skill).is_some() {
            return;
        }
        if found
            .iter()
            .any(|d| d.name == name && d.kind == TrackedKind::Skill)
        {
            return;
        }
        let content_hash = hash_resource(TrackedKind::Skill, skill_dir).ok();
        found.push(DiscoveredResource {
            name,
            kind: TrackedKind::Skill,
            found_in: vec![DiscoveryLocation {
                tool: "filesystem".to_string(),
                path: skill_dir.to_string_lossy().to_string(),
            }],
            content_hash,
        });
        return;
    }

    // Look for agents/ directories → scan .md files inside for valid agent frontmatter
    if entry.file_type().is_dir() && entry.file_name() == "agents" {
        let entries = match std::fs::read_dir(path) {
            Ok(e) => e,
            Err(_) => return,
        };
        for child in entries.filter_map(|e| e.ok()) {
            let child_path = child.path();
            if child_path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            if child_path.is_symlink() {
                continue;
            }
            let fname = child_path.file_name().unwrap().to_string_lossy();
            if fname == "SKILL.md" || fname.eq_ignore_ascii_case("AGENTS.md") {
                continue;
            }
            if !has_valid_agent_frontmatter(&child_path) {
                continue;
            }
            let name = child_path
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .to_string();
            if cfg.find(&name, TrackedKind::Agent).is_some() {
                continue;
            }
            if found
                .iter()
                .any(|d| d.name == name && d.kind == TrackedKind::Agent)
            {
                continue;
            }
            let content_hash = inventory::hash_file(&child_path).ok();
            found.push(DiscoveredResource {
                name,
                kind: TrackedKind::Agent,
                found_in: vec![DiscoveryLocation {
                    tool: "filesystem".to_string(),
                    path: child_path.to_string_lossy().to_string(),
                }],
                content_hash,
            });
        }
    }
}

/// Broad scan from a root directory looking for SKILL.md and agent .md files.
fn broad_scan(root: &Path, cfg: &Config, found: &mut Vec<DiscoveredResource>) -> Result<()> {
    // Collect known dirs to skip (already scanned in pass 1)
    let known_dirs: Vec<PathBuf> = {
        let mut dirs = vec![config::shared_skills_dir(), config::shared_agents_dir()];
        for tool in &tools::installed_tools() {
            if let Some(d) = tool.skills_dir() {
                dirs.push(d);
            }
            if let Some(d) = tool.agents_dir() {
                dirs.push(d);
            }
        }
        dirs
    };

    for entry in walkdir::WalkDir::new(root)
        .max_depth(6)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            // Skip noise directories
            if e.file_type().is_dir() && SKIP_DIRS.contains(&name.as_ref()) {
                return false;
            }
            // Skip directories already scanned in pass 1
            if e.file_type().is_dir() && known_dirs.iter().any(|k| e.path() == k) {
                return false;
            }
            // A git repository owns its skills and agents: they are project
            // scoped. Adopting them would copy them into the global store and
            // fan them out to every tool and every project, so the broad scan
            // stops at repo roots. Install a repo resource on purpose with
            // `manage add <path>` or scan it with `sync --path`.
            if e.depth() > 0 && e.file_type().is_dir() && is_repo_root(e.path()) {
                return false;
            }
            true
        })
        .filter_map(|e| e.ok())
    {
        scan_walk_entry(&entry, cfg, found);
    }

    Ok(())
}

/// True when `dir` is the root of a git working tree (`.git` dir or worktree file).
fn is_repo_root(dir: &Path) -> bool {
    dir.join(".git").exists()
}

/// Targeted scan of user-specified paths. Same discovery logic as broad_scan but
/// without SKIP_DIRS filtering, allowing discovery in paths like `.local`.
fn targeted_scan(
    paths: &[PathBuf],
    cfg: &Config,
    found: &mut Vec<DiscoveredResource>,
) -> Result<()> {
    for scan_root in paths {
        if !scan_root.exists() {
            continue;
        }
        for entry in walkdir::WalkDir::new(scan_root)
            .max_depth(6)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            scan_walk_entry(&entry, cfg, found);
        }
    }
    Ok(())
}

fn scan_skills_dir(
    dir: &Path,
    tool: &dyn CodingTool,
    cfg: &Config,
    found: &mut Vec<DiscoveredResource>,
) -> Result<()> {
    // Convention: skills are {dir}/{name}/SKILL.md — one level deep.
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let skill_dir = entry.path();

        // Skip symlinks (managed) and non-directories
        if skill_dir.is_symlink() || !skill_dir.is_dir() {
            continue;
        }

        if !skill_dir.join("SKILL.md").exists() {
            continue;
        }

        let name = skill_dir.file_name().unwrap().to_string_lossy().to_string();

        if cfg.find(&name, TrackedKind::Skill).is_some() {
            continue;
        }

        let location = DiscoveryLocation {
            tool: tool.slug().to_string(),
            path: skill_dir.to_string_lossy().to_string(),
        };

        let content_hash = hash_resource(TrackedKind::Skill, &skill_dir).ok();

        if let Some(existing) = found
            .iter_mut()
            .find(|d| d.name == name && d.kind == TrackedKind::Skill)
        {
            if !existing.found_in.iter().any(|l| l.tool == tool.slug()) {
                existing.found_in.push(location);
            }
        } else {
            found.push(DiscoveredResource {
                name,
                kind: TrackedKind::Skill,
                found_in: vec![location],
                content_hash,
            });
        }
    }

    Ok(())
}

fn scan_agents_dir(
    dir: &Path,
    tool: &dyn CodingTool,
    cfg: &Config,
    found: &mut Vec<DiscoveredResource>,
) -> Result<()> {
    // Convention: agents are {dir}/{name}.md — flat files.
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();

        if path.is_symlink() {
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }

        let fname = path.file_name().unwrap().to_string_lossy();
        if fname == "SKILL.md" || fname.eq_ignore_ascii_case("AGENTS.md") {
            continue;
        }

        let name = path.file_stem().unwrap().to_string_lossy().to_string();

        if cfg.find(&name, TrackedKind::Agent).is_some() {
            continue;
        }

        let location = DiscoveryLocation {
            tool: tool.slug().to_string(),
            path: path.to_string_lossy().to_string(),
        };

        let content_hash = inventory::hash_file(&path).ok();

        if let Some(existing) = found
            .iter_mut()
            .find(|d| d.name == name && d.kind == TrackedKind::Agent)
        {
            if !existing.found_in.iter().any(|l| l.tool == tool.slug()) {
                existing.found_in.push(location);
            }
        } else {
            found.push(DiscoveredResource {
                name,
                kind: TrackedKind::Agent,
                found_in: vec![location],
                content_hash,
            });
        }
    }

    Ok(())
}

fn scan_shared_store(lockfile: &Config, found: &mut Vec<DiscoveredResource>) -> Result<()> {
    // Check skills in shared store not in lockfile
    let skills_dir = config::shared_skills_dir();
    if skills_dir.exists() {
        for entry in std::fs::read_dir(&skills_dir)?.filter_map(|e| e.ok()) {
            let path = entry.path();
            if !path.is_dir() || path.is_symlink() {
                continue;
            }
            if !path.join("SKILL.md").exists() {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            if lockfile.find(&name, TrackedKind::Skill).is_some() {
                continue;
            }
            if found
                .iter()
                .any(|d| d.name == name && d.kind == TrackedKind::Skill)
            {
                continue;
            }
            let content_hash = hash_resource(TrackedKind::Skill, &path).ok();
            found.push(DiscoveredResource {
                name,
                kind: TrackedKind::Skill,
                found_in: vec![DiscoveryLocation {
                    tool: "shared-store".to_string(),
                    path: path.to_string_lossy().to_string(),
                }],
                content_hash,
            });
        }
    }

    // Check agents in shared store not in lockfile
    let agents_dir = config::shared_agents_dir();
    if agents_dir.exists() {
        for entry in std::fs::read_dir(&agents_dir)?.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_symlink() {
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            if lockfile.find(&name, TrackedKind::Agent).is_some() {
                continue;
            }
            if found
                .iter()
                .any(|d| d.name == name && d.kind == TrackedKind::Agent)
            {
                continue;
            }
            let content_hash = inventory::hash_file(&path).ok();
            found.push(DiscoveredResource {
                name,
                kind: TrackedKind::Agent,
                found_in: vec![DiscoveryLocation {
                    tool: "shared-store".to_string(),
                    path: path.to_string_lossy().to_string(),
                }],
                content_hash,
            });
        }
    }

    Ok(())
}

/// Adopt a single discovered resource: move to shared store, update lockfile.
pub fn adopt(
    cfg: &mut Config,
    name: &str,
    kind: TrackedKind,
    tool_slugs: Option<&[String]>,
    all_tools: bool,
    copy: bool,
) -> Result<()> {
    // Already managed?
    if cfg.find(name, kind).is_some() {
        return Err(AppError::AlreadyExists(format!(
            "{kind} '{name}' is already managed"
        )));
    }

    // Find in discovery cache
    let discovered = cfg
        .discovered
        .iter()
        .find(|d| d.name == name && d.kind == kind)
        .ok_or_else(|| {
            AppError::Other(format!(
                "{kind} '{name}' not found in discovery cache. Run `anycontext status` first."
            ))
        })?
        .clone();

    let source_loc = &discovered.found_in[0];
    let source_path = Path::new(&source_loc.path);

    let resource_kind: ResourceKind = kind.into();

    // Determine if already in shared store or needs copying
    let is_shared_store = source_loc.tool == "shared-store";

    let (relative_path, abs_dest) = match kind {
        TrackedKind::Skill => {
            let dest = config::shared_skills_dir().join(name);
            if !is_shared_store {
                if dest.exists() {
                    return Err(AppError::AlreadyExists(format!(
                        "Skill directory already exists at {}",
                        dest.display()
                    )));
                }
                copy_dir(source_path, &dest)?;
            }
            (format!("skills/{name}"), dest)
        }
        TrackedKind::Agent => {
            let dest = config::shared_agents_dir().join(format!("{name}.md"));
            if !is_shared_store {
                if dest.exists() {
                    return Err(AppError::AlreadyExists(format!(
                        "Agent file already exists at {}",
                        dest.display()
                    )));
                }
                std::fs::copy(source_path, &dest)?;
            }
            (format!("agents/{name}.md"), dest)
        }
        // New entity types — adopt in-place (no copy to shared store)
        _ => {
            let abs = source_path.to_path_buf();
            let relative = source_path.to_string_lossy().to_string();
            (relative, abs)
        }
    };

    let hash = hash_resource(kind, &abs_dest)?;

    // Originals are never modified or deleted. A non-shared-store origin
    // (e.g. a skill living in a git repo) becomes the resource's upstream:
    // `manage update` and `sync` re-copy source → shared store, so the
    // relationship is a sync, never a symlink left behind in the source.
    let (source, source_type) =
        if is_shared_store || !matches!(kind, TrackedKind::Skill | TrackedKind::Agent) {
            ("discovered".to_string(), SourceType::Discovered)
        } else {
            (source_loc.path.clone(), SourceType::Local)
        };

    let tracked = TrackedResource::new(
        name.to_string(),
        kind,
        source,
        source_type,
        relative_path,
        hash,
    );

    cfg.add(tracked);

    // Link to additional tools if requested
    let slugs = resolve_tool_slugs(tool_slugs, all_tools);
    if !slugs.is_empty() {
        link::link_to_tools(cfg, resource_kind, name, &slugs, copy)?;
    }

    eprintln!(
        "  {} Adopted {} '{}'",
        style("✓").green().bold(),
        kind,
        name
    );

    // Remove from discovery cache
    cfg.discovered
        .retain(|d| !(d.name == name && d.kind == kind));

    Ok(())
}

/// Adopt all discovered resources.
pub fn adopt_all(cfg: &mut Config, all_tools: bool, copy: bool) -> Result<()> {
    let to_adopt: Vec<(String, TrackedKind)> = cfg
        .discovered
        .iter()
        .map(|d| (d.name.clone(), d.kind))
        .collect();

    if to_adopt.is_empty() {
        eprintln!(
            "  {} Nothing to adopt. Run `anycontext status` first.",
            style("~").yellow()
        );
        return Ok(());
    }

    let tool_slugs: Option<Vec<String>> = if all_tools { None } else { Some(Vec::new()) };

    for (name, kind) in &to_adopt {
        if let Err(e) = adopt(cfg, name, *kind, tool_slugs.as_deref(), all_tools, copy) {
            eprintln!(
                "  {} Could not adopt {} '{}': {e}",
                style("✗").red(),
                kind,
                name
            );
        }
    }

    Ok(())
}

/// Show full inventory status from lockfile + config cache.
pub fn status(cfg: &Config, json: bool) -> Result<()> {
    if json {
        let managed: Vec<serde_json::Value> = cfg
            .resources
            .iter()
            .map(|r| {
                serde_json::json!({
                    "name": r.name,
                    "kind": format!("{}", r.kind),
                    "source": r.source,
                    "source_type": r.source_type,
                    "hash": r.hash,
                    "links": r.links.iter().map(|l| {
                        serde_json::json!({
                            "tool": l.tool,
                            "strategy": l.strategy,
                            "suspended": l.suspended,
                        })
                    }).collect::<Vec<_>>(),
                })
            })
            .collect();
        let unmanaged: Vec<serde_json::Value> = cfg
            .discovered
            .iter()
            .map(|d| {
                serde_json::json!({
                    "name": d.name,
                    "kind": format!("{}", d.kind),
                    "found_in": d.found_in.iter().map(|l| &l.tool).collect::<Vec<_>>(),
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "managed": managed,
                "unmanaged": unmanaged,
            }))?
        );
        return Ok(());
    }

    // Managed resources
    println!("  {}", style("Managed Resources").bold().underlined());
    if cfg.resources.is_empty() {
        println!("  (none)");
    } else {
        for r in &cfg.resources {
            let tools: Vec<String> = r
                .links
                .iter()
                .map(|l| {
                    if l.suspended {
                        format!("{} (off)", l.tool)
                    } else {
                        l.tool.clone()
                    }
                })
                .collect();
            println!(
                "  {} {:<35} {:<15} {}",
                style("●").green(),
                r.name,
                format!("{}", r.kind),
                if tools.is_empty() {
                    "(unlinked)".to_string()
                } else {
                    tools.join(", ")
                }
            );
        }
    }

    // Unmanaged resources
    println!("\n  {}", style("Unmanaged Resources").bold().underlined());
    if cfg.discovered.is_empty() {
        println!("  (none found)");
    } else {
        for d in &cfg.discovered {
            let tools: Vec<&str> = d.found_in.iter().map(|l| l.tool.as_str()).collect();
            println!(
                "  {} {:<35} {:<15} {}",
                style("○").dim(),
                d.name,
                format!("{}", d.kind),
                tools.join(", ")
            );
        }
    }

    Ok(())
}

/// Scan decoded project roots for all project files (AGENTS.md, instruction files, llms.txt).
/// Uses the unified project file registry — no hardcoded filenames.
/// Only considers directories that are git repositories (contain .git).
fn scan_project_configs(cfg: &Config, found: &mut Vec<DiscoveredResource>) {
    let project_infos = memory::scan_project_infos();

    for p in &project_infos {
        let Some(ref pp) = p.project_path else {
            continue;
        };

        // Only scan actual git repositories
        if !pp.join(".git").exists() {
            continue;
        }

        let project_name = pp
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| p.encoded_name.clone());

        // Single loop: discover all project files from the registry
        for (spec, file_path) in project_files::find_in_project(pp) {
            let name = format!("{project_name}/{}", spec.filename);
            if cfg.find(&name, spec.kind).is_none() && !found.iter().any(|d| d.name == name) {
                let content_hash = if spec.is_directory {
                    inventory::hash_dir(&file_path).ok()
                } else {
                    inventory::hash_file(&file_path).ok()
                };
                found.push(DiscoveredResource {
                    name,
                    kind: spec.kind,
                    found_in: vec![DiscoveryLocation {
                        tool: spec.editor.to_string(),
                        path: file_path.to_string_lossy().to_string(),
                    }],
                    content_hash,
                });
            }
        }
    }

    // Global files (instruction files with global_path set)
    for (spec, file_path) in project_files::find_global() {
        let name = format!("global/{}", spec.filename);
        if cfg.find(&name, spec.kind).is_none() && !found.iter().any(|d| d.name == name) {
            let content_hash = if spec.is_directory {
                inventory::hash_dir(&file_path).ok()
            } else {
                inventory::hash_file(&file_path).ok()
            };
            found.push(DiscoveredResource {
                name,
                kind: spec.kind,
                found_in: vec![DiscoveryLocation {
                    tool: spec.editor.to_string(),
                    path: file_path.to_string_lossy().to_string(),
                }],
                content_hash,
            });
        }
    }
}

/// Scan Claude Code memory files as discoverable entities.
fn scan_memory_files(cfg: &Config, found: &mut Vec<DiscoveredResource>) {
    let memories = memory::scan_memories();

    for m in &memories {
        let project_name = m
            .project_path
            .as_deref()
            .and_then(|p| {
                std::path::Path::new(p)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
            })
            .unwrap_or_else(|| m.project_name.clone());

        let name = format!("{project_name}/{}", m.name);
        if cfg.find(&name, TrackedKind::Memory).is_none() && !found.iter().any(|d| d.name == name) {
            found.push(DiscoveredResource {
                name,
                kind: TrackedKind::Memory,
                found_in: vec![DiscoveryLocation {
                    tool: "claude-code".to_string(),
                    path: m.file_path.to_string_lossy().to_string(),
                }],
                content_hash: inventory::hash_file(&m.file_path).ok(),
            });
        }
    }
}

/// Scan the canonical plan store (`~/.agents/plans/*.md`) for untracked plans.
fn scan_plans_dir(cfg: &Config, found: &mut Vec<DiscoveredResource>) {
    let dir = config::shared_plans_dir();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_symlink() || path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        if cfg.find(&name, TrackedKind::Plan).is_some()
            || found
                .iter()
                .any(|d| d.name == name && d.kind == TrackedKind::Plan)
        {
            continue;
        }
        found.push(DiscoveredResource {
            name,
            kind: TrackedKind::Plan,
            found_in: vec![DiscoveryLocation {
                tool: "shared-store".to_string(),
                path: path.to_string_lossy().to_string(),
            }],
            content_hash: inventory::hash_file(&path).ok(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_skill(parent: &Path, name: &str) {
        let dir = parent.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("SKILL.md"),
            format!("---\nname: {name}\ndescription: test skill\n---\n\nbody\n"),
        )
        .unwrap();
    }

    #[test]
    fn broad_scan_skips_noise_dirs_targeted_scan_does_not() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write_skill(&root.join("projects"), "visible-skill");
        write_skill(&root.join("node_modules"), "dep-skill");
        write_skill(&root.join(".git"), "git-skill");

        let cfg = Config::empty();
        let mut found = Vec::new();
        broad_scan(root, &cfg, &mut found).unwrap();
        let names: Vec<&str> = found.iter().map(|d| d.name.as_str()).collect();
        assert!(names.contains(&"visible-skill"), "found: {names:?}");
        assert!(!names.contains(&"dep-skill"), "found: {names:?}");
        assert!(!names.contains(&"git-skill"), "found: {names:?}");

        let mut found = Vec::new();
        targeted_scan(&[root.join("node_modules")], &cfg, &mut found).unwrap();
        let names: Vec<&str> = found.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["dep-skill"]);
    }

    #[test]
    fn broad_scan_leaves_repo_scoped_skills_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let repo = root.join("github").join("saige");
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        write_skill(&repo.join("skills"), "repo-skill");
        write_skill(&repo.join(".claude").join("skills"), "repo-dev-skill");
        write_skill(&root.join("loose"), "loose-skill");

        let cfg = Config::empty();
        let mut found = Vec::new();
        broad_scan(root, &cfg, &mut found).unwrap();
        let names: Vec<&str> = found.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["loose-skill"]);

        // An explicit scan of the repo still finds its skills.
        let mut found = Vec::new();
        targeted_scan(&[repo], &cfg, &mut found).unwrap();
        let mut names: Vec<&str> = found.iter().map(|d| d.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["repo-dev-skill", "repo-skill"]);
    }

    #[test]
    fn broad_scan_discovers_agents_with_valid_frontmatter_only() {
        let tmp = tempfile::tempdir().unwrap();
        let agents = tmp.path().join("proj").join("agents");
        std::fs::create_dir_all(&agents).unwrap();
        std::fs::write(
            agents.join("helper.md"),
            "---\nname: helper\ndescription: test agent\n---\n\nbody\n",
        )
        .unwrap();
        std::fs::write(agents.join("notes.md"), "just notes, no frontmatter\n").unwrap();

        let cfg = Config::empty();
        let mut found = Vec::new();
        broad_scan(tmp.path(), &cfg, &mut found).unwrap();
        let agent_names: Vec<&str> = found
            .iter()
            .filter(|d| d.kind == TrackedKind::Agent)
            .map(|d| d.name.as_str())
            .collect();
        assert_eq!(agent_names, ["helper"]);
    }

    #[test]
    fn has_valid_agent_frontmatter_requires_name_and_description() {
        let tmp = tempfile::tempdir().unwrap();
        let ok = tmp.path().join("ok.md");
        std::fs::write(&ok, "---\nname: x\ndescription: y\n---\nbody\n").unwrap();
        assert!(has_valid_agent_frontmatter(&ok));

        let missing_field = tmp.path().join("missing.md");
        std::fs::write(&missing_field, "---\nname: x\n---\nbody\n").unwrap();
        assert!(!has_valid_agent_frontmatter(&missing_field));

        let no_frontmatter = tmp.path().join("plain.md");
        std::fs::write(&no_frontmatter, "no frontmatter here\n").unwrap();
        assert!(!has_valid_agent_frontmatter(&no_frontmatter));
    }
}
