use std::path::Path;

use crate::config;
use crate::error::{AppError, Result};
use crate::inventory::{Config, LinkStrategy, ResourceLink, TrackedKind};
use crate::ir::ResourceKind;
use crate::tools;

pub fn link(
    cfg: &mut Config,
    kind: ResourceKind,
    name: &str,
    tool_slug: &str,
    copy: bool,
) -> Result<()> {
    let tool =
        tools::find_tool(tool_slug).ok_or_else(|| AppError::ToolNotFound(tool_slug.into()))?;

    let (shared_dir, tool_dir) = match kind {
        ResourceKind::Skill => {
            let shared = config::shared_skills_dir().join(name);
            if !shared.exists() {
                return Err(AppError::SkillNotFound(name.into()));
            }
            let dir = tool.skills_dir().ok_or_else(|| {
                AppError::Other(format!("{} doesn't support skills", tool.name()))
            })?;
            (shared, dir)
        }
        ResourceKind::Agent => {
            let shared = config::shared_agents_dir().join(format!("{name}.md"));
            if !shared.exists() {
                return Err(AppError::AgentNotFound(name.into()));
            }
            let dir = tool.agents_dir().ok_or_else(|| {
                AppError::Other(format!("{} doesn't support agents", tool.name()))
            })?;
            (shared, dir)
        }
        _ => {
            return Err(AppError::Other(format!(
                "linking {kind} resources is not yet supported"
            )));
        }
    };

    std::fs::create_dir_all(&tool_dir)?;

    let link_path = match kind {
        ResourceKind::Skill => tool_dir.join(name),
        ResourceKind::Agent => tool_dir.join(format!("{name}.md")),
        _ => unreachable!("handled above"),
    };

    if link_path.exists() || link_path.is_symlink() {
        return Err(AppError::AlreadyExists(format!(
            "{name} is already linked to {}",
            tool.slug()
        )));
    }

    // A resource whose profiles are all off is not put into a tool directory.
    // Record where the link belongs so turning a profile on creates it.
    let tracked_kind: TrackedKind = kind.into();
    let blocking = super::profile::blocking_profiles(cfg, tracked_kind, name);
    if !blocking.is_empty() {
        let strategy = if copy || kind == ResourceKind::Agent {
            LinkStrategy::Copy
        } else {
            LinkStrategy::Symlink
        };
        if let Some(resource) = cfg.find_mut(name, tracked_kind) {
            resource.links.retain(|l| l.tool != tool_slug);
            resource
                .links
                .push(ResourceLink::suspended(tool_slug, strategy, &link_path));
        }
        eprintln!(
            "  recorded {} '{}' for {}, not linked: it is off in profile {} (`anycontext profile on {}` links it)",
            kind,
            name,
            tool.name(),
            blocking.join(", "),
            blocking[0]
        );
        return Ok(());
    }

    let strategy = if copy || kind == ResourceKind::Agent {
        if shared_dir.is_dir() {
            crate::ops::manage::copy_dir(&shared_dir, &link_path)?;
        } else {
            super::agent_render::write(&shared_dir, &link_path, tool_slug)?;
        }
        eprintln!("  copied {} '{}' to {}", kind, name, tool.name());
        LinkStrategy::Copy
    } else {
        let target = make_relative(&link_path, &shared_dir);
        std::os::unix::fs::symlink(&target, &link_path)?;
        eprintln!("  Linked {} '{}' to {}", kind, name, tool.name());
        LinkStrategy::Symlink
    };

    // Record the link in config, replacing any stale record for this tool.
    if let Some(resource) = cfg.find_mut(name, tracked_kind) {
        resource.links.retain(|l| l.tool != tool_slug);
        resource.links.push(ResourceLink::written(
            tracked_kind,
            tool_slug,
            strategy,
            &link_path,
        ));
    }

    Ok(())
}

pub fn unlink(cfg: &mut Config, kind: ResourceKind, name: &str, tool_slug: &str) -> Result<()> {
    let tool =
        tools::find_tool(tool_slug).ok_or_else(|| AppError::ToolNotFound(tool_slug.into()))?;

    let tool_dir = match kind {
        ResourceKind::Skill => tool.skills_dir(),
        ResourceKind::Agent => tool.agents_dir(),
        _ => {
            return Err(AppError::Other(format!(
                "unlinking {kind} resources is not yet supported"
            )));
        }
    }
    .ok_or_else(|| AppError::Other(format!("{} doesn't support {}s", tool.name(), kind)))?;

    let link_path = match kind {
        ResourceKind::Skill => tool_dir.join(name),
        ResourceKind::Agent => tool_dir.join(format!("{name}.md")),
        _ => unreachable!("handled above"),
    };

    let tracked_kind: TrackedKind = kind.into();
    let is_tracked_link = cfg
        .find(name, tracked_kind)
        .is_some_and(|r| r.links.iter().any(|l| l.tool == tool_slug));
    // A suspended link (its profile is off) has a record and nothing on disk.
    let is_suspended = cfg
        .find(name, tracked_kind)
        .is_some_and(|r| r.links.iter().any(|l| l.tool == tool_slug && l.suspended));

    if link_path.is_symlink() {
        std::fs::remove_file(&link_path)?;
    } else if is_tracked_link && link_path.exists() {
        // Copy-strategy link — remove the copied file or directory.
        if link_path.is_dir() {
            std::fs::remove_dir_all(&link_path)?;
        } else {
            std::fs::remove_file(&link_path)?;
        }
    } else if !is_suspended {
        return Err(AppError::Other(format!(
            "{name} is not linked to {}",
            tool.slug()
        )));
    }

    eprintln!("Unlinked {} '{}' from {}", kind, name, tool.name());

    // Remove the link record from config
    if let Some(resource) = cfg.find_mut(name, tracked_kind) {
        resource.links.retain(|l| l.tool != tool_slug);
    }

    Ok(())
}

pub fn link_to_tools(
    cfg: &mut Config,
    kind: ResourceKind,
    name: &str,
    tool_slugs: &[String],
    copy: bool,
) -> Result<()> {
    for slug in tool_slugs {
        if let Err(e) = link(cfg, kind, name, slug, copy) {
            eprintln!("Warning: could not link to {slug}: {e}");
        }
    }
    Ok(())
}

pub fn unlink_from_all(cfg: &mut Config, kind: ResourceKind, name: &str) -> Result<()> {
    if !matches!(kind, ResourceKind::Skill | ResourceKind::Agent) {
        return Ok(());
    }
    // Copy-strategy links aren't discoverable by scanning for symlinks, so
    // start from the link records in config, then add any symlinks on disk.
    let tracked_kind: TrackedKind = kind.into();
    let mut slugs: Vec<String> = cfg
        .find(name, tracked_kind)
        .map(|r| r.links.iter().map(|l| l.tool.clone()).collect())
        .unwrap_or_default();
    for tool in tools::installed_tools() {
        let linked = match kind {
            ResourceKind::Skill => tool.linked_skills(),
            ResourceKind::Agent => tool.linked_agents(),
            _ => continue,
        };
        if linked.contains(&name.to_string()) && !slugs.iter().any(|s| s == tool.slug()) {
            slugs.push(tool.slug().to_string());
        }
    }
    for slug in slugs {
        if let Err(e) = unlink(cfg, kind, name, &slug) {
            eprintln!("Warning: could not unlink from {slug}: {e}");
        }
    }
    Ok(())
}

/// Compute a relative path from `from` to `to`.
pub(crate) fn make_relative(from: &Path, to: &Path) -> std::path::PathBuf {
    let from_dir = from.parent().unwrap();
    pathdiff::diff_paths(to, from_dir).unwrap_or_else(|| to.to_path_buf())
}

/// Repair explicitly tracked destinations (agents are always rendered copies).
/// Reconciles existing links into config tracking, then creates missing ones.
/// Returns (reconciled, created) counts.
pub fn ensure_all_links(cfg: &mut Config, copy: bool) -> Result<(usize, usize)> {
    let installed = tools::installed_tools();
    let mut reconciled = 0;
    let mut created = 0;

    // Phase 1: Reconcile existing symlinks/copies that aren't tracked in config.
    // This adopts links created by older versions or external tools.
    let reconcile_ops: Vec<_> = cfg
        .resources
        .iter()
        .flat_map(|resource| {
            let kind: ResourceKind = resource.kind.into();
            if !matches!(kind, ResourceKind::Skill | ResourceKind::Agent) {
                return Vec::new();
            }
            installed
                .iter()
                .filter_map(|tool| {
                    // Skip if already tracked
                    if resource.links.iter().any(|l| l.tool == tool.slug()) {
                        return None;
                    }

                    let tool_dir = match kind {
                        ResourceKind::Skill => tool.skills_dir(),
                        ResourceKind::Agent => tool.agents_dir(),
                        _ => None,
                    }?;

                    let link_path = match kind {
                        ResourceKind::Skill => tool_dir.join(&resource.name),
                        ResourceKind::Agent => tool_dir.join(format!("{}.md", resource.name)),
                        _ => return None,
                    };

                    // Only reconcile if link exists on disk but isn't in config
                    if !link_path.exists() && !link_path.is_symlink() {
                        return None;
                    }

                    let strategy = if link_path.is_symlink() {
                        LinkStrategy::Symlink
                    } else {
                        LinkStrategy::Copy
                    };

                    Some((
                        resource.name.clone(),
                        resource.kind,
                        tool.slug().to_string(),
                        link_path,
                        strategy,
                    ))
                })
                .collect()
        })
        .collect();

    for (name, tracked_kind, tool_slug, link_path, strategy) in reconcile_ops {
        if let Some(resource) = cfg.find_mut(&name, tracked_kind) {
            // Found on disk, not written by this run: no baseline hash. `sync`
            // records one once the copy is seen to match the store.
            resource.links.push(ResourceLink {
                tool: tool_slug,
                strategy,
                path: link_path.to_string_lossy().to_string(),
                hash: None,
                suspended: false,
            });
            reconciled += 1;
        }
    }

    // Phase 2: Repair missing links without opting resources into new tools.
    let link_ops: Vec<_> = cfg
        .resources
        .iter()
        .flat_map(|resource| {
            let kind: ResourceKind = resource.kind.into();
            if !matches!(kind, ResourceKind::Skill | ResourceKind::Agent) {
                return Vec::new();
            }
            installed
                .iter()
                // A suspended link is absent on purpose: its profile is off.
                .filter(|tool| {
                    resource
                        .links
                        .iter()
                        .any(|link| link.tool == tool.slug() && !link.suspended)
                })
                .filter_map(|tool| {
                    let tool_dir = match kind {
                        ResourceKind::Skill => tool.skills_dir(),
                        ResourceKind::Agent => tool.agents_dir(),
                        _ => None,
                    }?;

                    let link_path = match kind {
                        ResourceKind::Skill => tool_dir.join(&resource.name),
                        ResourceKind::Agent => tool_dir.join(format!("{}.md", resource.name)),
                        _ => return None,
                    };

                    if link_path.exists() || link_path.is_symlink() {
                        return None;
                    }

                    let shared_path = match kind {
                        ResourceKind::Skill => config::shared_skills_dir().join(&resource.name),
                        ResourceKind::Agent => {
                            config::shared_agents_dir().join(format!("{}.md", resource.name))
                        }
                        _ => return None,
                    };

                    if !shared_path.exists() {
                        return None;
                    }

                    Some((
                        resource.name.clone(),
                        resource.kind,
                        tool.slug().to_string(),
                        tool_dir,
                        link_path,
                        shared_path,
                    ))
                })
                .collect()
        })
        .collect();

    for (name, tracked_kind, tool_slug, tool_dir, link_path, shared_path) in link_ops {
        std::fs::create_dir_all(&tool_dir)?;

        let strategy = if copy || tracked_kind == TrackedKind::Agent {
            if shared_path.is_dir() {
                crate::ops::manage::copy_dir(&shared_path, &link_path)?;
            } else {
                super::agent_render::write(&shared_path, &link_path, &tool_slug)?;
            }
            LinkStrategy::Copy
        } else {
            let target = make_relative(&link_path, &shared_path);
            std::os::unix::fs::symlink(&target, &link_path)?;
            LinkStrategy::Symlink
        };

        // Record link in config
        if let Some(resource) = cfg.find_mut(&name, tracked_kind) {
            let written = ResourceLink::written(tracked_kind, &tool_slug, strategy, &link_path);
            if let Some(existing) = resource.links.iter_mut().find(|l| l.tool == tool_slug) {
                *existing = written;
            } else {
                resource.links.push(written);
            }
        }

        created += 1;
    }

    Ok((reconciled, created))
}
