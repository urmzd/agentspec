use std::path::{Path, PathBuf};

use console::style;

use crate::error::Result;
use crate::inventory::Config;
use crate::mcp;
use crate::ops::{discover, link, profile, project_sync, reconcile, refresh, verify};

/// Run the full sync pipeline: discover → adopt → link → verify.
pub fn sync(
    cfg: &mut Config,
    root: Option<&Path>,
    fast: bool,
    auto_adopt: bool,
    json: bool,
    extra_paths: &[PathBuf],
) -> Result<()> {
    // 0. Retire bundled skills an earlier release installed under another
    //    name, so upgrades that never run `bootstrap` drop them too.
    for note in crate::ops::bootstrap::retire_bundled_skills(cfg)? {
        if !json {
            println!("  {} {note}", style("✓").green());
        }
    }

    // 1. Discover
    if !json {
        println!("  {} Scanning for resources...", style("→").cyan());
    }

    let broad_root = if fast { None } else { root };
    discover::refresh_cache_with_root(cfg, broad_root, extra_paths)?;

    let discovered_count = cfg.discovered.len();

    if !json && discovered_count > 0 {
        println!(
            "  {} Found {} unmanaged resource(s)",
            style("○").dim(),
            discovered_count
        );
    }

    // 2. Adopt
    if auto_adopt && discovered_count > 0 {
        if !json {
            println!("  {} Adopting resources...", style("→").cyan());
        }
        discover::adopt_all(cfg, false, false)?;
    }

    // 3. Refresh local-sourced resources from their origins (e.g. skills that
    // live in a repo), so origin → shared store → copy links stay in sync.
    if !json {
        println!("  {} Refreshing local sources...", style("→").cyan());
    }
    let (refreshed, refresh_failed) = refresh::update_local_sources(cfg);
    if !json && refreshed > 0 {
        println!(
            "  {} Refreshed {} resource(s) from local sources",
            style("✓").green().bold(),
            refreshed
        );
    }
    if !json && refresh_failed > 0 {
        println!(
            "  {} {} local source(s) failed to refresh",
            style("✗").red().bold(),
            refresh_failed
        );
    }

    // 4. Reconcile existing links and repair explicitly tracked destinations
    if !json {
        println!("  {} Ensuring links...", style("→").cyan());
    }
    let (reconciled, linked) = link::ensure_all_links(cfg, true)?;
    if !json && reconciled > 0 {
        println!(
            "  {} Reconciled {} existing link(s) into tracking",
            style("~").yellow(),
            reconciled
        );
    }
    if !json && linked > 0 {
        println!(
            "  {} Created {} new link(s)",
            style("✓").green().bold(),
            linked
        );
    }

    // Profiles: take the links of turned-off resources out of tool
    // directories and put back the ones that were turned on, so an edit to
    // ~/.agents/profiles.yml takes effect on the next sync.
    let profiles_applied = match profile::apply(cfg) {
        Ok(applied) => applied,
        Err(e) => {
            eprintln!("  {} profiles not applied: {e}", style("⚠").yellow().bold());
            profile::Applied::default()
        }
    };
    if !json && profiles_applied.suspended + profiles_applied.restored > 0 {
        println!(
            "  {} Profiles: removed {} link(s), restored {}",
            style("~").yellow(),
            profiles_applied.suspended,
            profiles_applied.restored
        );
    }

    // 5. Resync tracked projects
    if !json {
        println!("  {} Resyncing tracked projects...", style("→").cyan());
    }
    let (projects_resynced, files_updated) = project_sync::resync_all(cfg, json).unwrap_or((0, 0));

    // 6. Adopt MCP servers from each tool's own (user-level) config into the
    // canonical store, then link every stored server to all MCP-capable tools.
    // A project's .mcp.json is project scoped: the tool already loads it inside
    // that project, and adopting it here would install the server globally for
    // every tool and every project. Add one globally on purpose with `mcp add`.
    if !json {
        println!("  {} Syncing MCP servers...", style("→").cyan());
    }
    let _ = mcp::adopt_from_tools();
    let _ = mcp::link_all_stored();

    // 7. Reconcile ordinary change so it never reads as an integrity issue:
    // follow observed files and store updates, drop records for files that
    // are gone, and rewrite tool copies that are only behind the store.
    if !json {
        println!("  {} Reconciling tracked content...", style("→").cyan());
    }
    let reconciled_content = reconcile::reconcile(cfg);
    if !json {
        if reconciled_content.records_updated > 0 {
            println!(
                "  {} Followed {} changed resource(s)",
                style("✓").green().bold(),
                reconciled_content.records_updated
            );
        }
        if reconciled_content.copies_refreshed > 0 {
            println!(
                "  {} Refreshed {} stale tool copy(ies)",
                style("✓").green().bold(),
                reconciled_content.copies_refreshed
            );
        }
        if reconciled_content.records_dropped > 0 {
            println!(
                "  {} Dropped {} record(s) for files that no longer exist",
                style("~").yellow(),
                reconciled_content.records_dropped
            );
        }
    }

    // 8. Verify integrity: only what a person has to look at is left.
    let issues = verify::verify_integrity(cfg)?;

    // 9. Report
    if json {
        let report = serde_json::json!({
            "managed": cfg.resources.len(),
            "discovered": cfg.discovered.len(),
            "links_reconciled": reconciled,
            "links_created": linked,
            "projects_resynced": projects_resynced,
            "files_updated": files_updated,
            "records_updated": reconciled_content.records_updated,
            "records_dropped": reconciled_content.records_dropped,
            "copies_refreshed": reconciled_content.copies_refreshed,
            "profile_links_suspended": profiles_applied.suspended,
            "profile_links_restored": profiles_applied.restored,
            "integrity_issues": issues.len(),
        });
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        if !issues.is_empty() {
            verify::warn_integrity_issues(&issues);
        }

        let managed = cfg.resources.len();
        let remaining = cfg.discovered.len();

        println!();
        println!(
            "  {} {} managed, {} unmanaged, {} integrity issue(s)",
            if issues.is_empty() {
                style("✓").green().bold()
            } else {
                style("⚠").yellow().bold()
            },
            managed,
            remaining,
            issues.len()
        );

        if remaining > 0 {
            println!(
                "  {} Run with --adopt to consolidate unmanaged resources",
                style("→").dim()
            );
        }
        if !issues.is_empty() {
            println!(
                "  {} Run `anycontext manage verify --help` for how to resolve integrity issues",
                style("→").dim()
            );
        }
    }

    Ok(())
}
