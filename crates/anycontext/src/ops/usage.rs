//! `anycontext usage`: scan every tool's sessions and report tokens, cost,
//! effort and call counts next to the managed inventory.

use std::collections::HashSet;

use crate::error::Result;
use crate::inventory::{self, TrackedKind};
use crate::usage::{self, Inventory, Query, pricing::PriceBook};

pub fn run(query: &Query, top: usize, json: bool) -> Result<()> {
    let cfg = inventory::load_config()?;
    let count = |k: TrackedKind| cfg.resources.iter().filter(|r| r.kind == k).count();

    let managed_skills: Vec<String> = cfg
        .resources
        .iter()
        .filter(|r| r.kind == TrackedKind::Skill)
        .map(|r| r.name.clone())
        .collect();
    let known_skills: HashSet<String> = managed_skills
        .iter()
        .cloned()
        .chain(
            cfg.discovered
                .iter()
                .filter(|d| d.kind == TrackedKind::Skill)
                .map(|d| d.name.clone()),
        )
        .collect();

    let inv = Inventory {
        skills: managed_skills.len(),
        agents: count(TrackedKind::Agent),
        memories: count(TrackedKind::Memory),
        plans: count(TrackedKind::Plan),
        project_configs: count(TrackedKind::ProjectConfig),
        instruction_files: count(TrackedKind::InstructionFile),
        mcp_servers: crate::mcp::list_stored().len(),
        profiles: crate::profiles::ProfilesFile::load()
            .map(|p| p.profiles.len())
            .unwrap_or(0),
        unmanaged: cfg.discovered.len(),
        unused_skills: Vec::new(),
    };

    let book = PriceBook::load();
    let sessions = usage::collect(query, &book)?;
    let report = usage::aggregate(&sessions, query, &known_skills, inv, &managed_skills, &book);

    if json {
        println!("{}", serde_json::to_string(&report)?);
    } else {
        usage::render::print(&report, top);
    }
    Ok(())
}
