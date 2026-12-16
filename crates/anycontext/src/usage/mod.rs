//! Usage statistics across every AI coding tool's sessions: tokens and
//! estimated cost split by tool, model, effort, project and day, plus how
//! often each skill, subagent, MCP server, tool and slash command was called.

pub mod pricing;
pub mod render;
pub mod scan;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::AddAssign;

use chrono::{DateTime, NaiveDate, Utc};
use rayon::prelude::*;
use serde::Serialize;

use crate::error::Result;
use crate::session::adapter::SessionAdapter;
use crate::session::adapters;
use crate::session::ir::SessionMetaIR;
use pricing::PriceBook;

/// Token counts and estimated cost. `input` excludes cache reads and writes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Tokens {
    pub requests: u64,
    pub input: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub output: u64,
    /// Thinking tokens; already counted inside `output`.
    pub reasoning: u64,
    pub cost_usd: f64,
    /// Requests on a model with no known price; `cost_usd` leaves them out.
    pub unpriced_requests: u64,
}

impl Tokens {
    pub fn request(
        input: u64,
        cache_read: u64,
        cache_write: u64,
        output: u64,
        reasoning: u64,
        cost: Option<f64>,
    ) -> Self {
        Self {
            requests: 1,
            input,
            cache_read,
            cache_write,
            output,
            reasoning,
            cost_usd: cost.unwrap_or(0.0),
            unpriced_requests: u64::from(cost.is_none()),
        }
    }

    pub fn total(&self) -> u64 {
        self.input + self.cache_read + self.cache_write + self.output
    }
}

impl AddAssign for Tokens {
    fn add_assign(&mut self, o: Self) {
        self.requests += o.requests;
        self.input += o.input;
        self.cache_read += o.cache_read;
        self.cache_write += o.cache_write;
        self.output += o.output;
        self.reasoning += o.reasoning;
        self.cost_usd += o.cost_usd;
        self.unpriced_requests += o.unpriced_requests;
    }
}

/// One model call.
#[derive(Debug, Clone)]
pub struct Request {
    /// Vendor message id, used to count a request copied into a resumed
    /// session only once.
    pub id: Option<String>,
    pub at: Option<DateTime<Utc>>,
    pub model: String,
    pub effort: Option<String>,
    pub tokens: Tokens,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CallKind {
    Tool,
    Skill,
    Agent,
    Mcp,
    /// A slash command the user typed.
    Command,
}

/// One tool call, or one slash command.
#[derive(Debug, Clone)]
pub struct Call {
    pub id: Option<String>,
    pub at: Option<DateTime<Utc>>,
    pub kind: CallKind,
    pub name: String,
}

/// Everything one session file says about usage.
#[derive(Debug, Clone, Default)]
pub struct SessionUsage {
    pub tool_slug: String,
    pub cwd: Option<String>,
    /// A subagent's transcript rather than a session a person started.
    pub child: bool,
    pub requests: Vec<Request>,
    pub calls: Vec<Call>,
}

/// Which sessions and which time window to count.
#[derive(Debug, Clone, Default)]
pub struct Query {
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
    /// Tool slug or alias (`claude`, `codex`, ...).
    pub source: Option<String>,
    /// Substring of the session's working directory.
    pub project: Option<String>,
}

/// Token totals for one value of a dimension (a model, an effort, a day...).
#[derive(Debug, Clone, Serialize)]
pub struct Split {
    pub key: String,
    /// Transcripts with a request here, subagent transcripts included.
    pub sessions: usize,
    #[serde(flatten)]
    pub tokens: Tokens,
}

/// How often one skill, subagent, MCP server, tool or command was called.
#[derive(Debug, Clone, Serialize)]
pub struct CallStat {
    pub name: String,
    pub calls: u64,
    /// Skills only: times the user typed it as a slash command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typed: Option<u64>,
    pub sessions: usize,
    pub last_used: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Totals {
    /// Sessions a person started.
    pub sessions: usize,
    /// Subagent transcripts, counted apart from `sessions`.
    pub subagent_runs: usize,
    pub active_days: usize,
    pub tools: usize,
    #[serde(flatten)]
    pub tokens: Tokens,
    /// Models with no known price, so the cost leaves them out.
    pub unpriced_models: Vec<String>,
}

/// Managed resources, for scale next to what was actually used.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Inventory {
    pub skills: usize,
    pub agents: usize,
    pub memories: usize,
    pub plans: usize,
    pub project_configs: usize,
    pub instruction_files: usize,
    pub mcp_servers: usize,
    pub profiles: usize,
    /// Found on disk but not managed yet.
    pub unmanaged: usize,
    /// Managed skills that no session in the window called.
    pub unused_skills: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
    pub totals: Totals,
    pub by_tool: Vec<Split>,
    pub by_model: Vec<Split>,
    pub by_effort: Vec<Split>,
    pub by_project: Vec<Split>,
    pub by_day: Vec<Split>,
    pub skills: Vec<CallStat>,
    pub agents: Vec<CallStat>,
    pub mcp_servers: Vec<CallStat>,
    pub tools: Vec<CallStat>,
    pub commands: Vec<CallStat>,
    pub inventory: Inventory,
}

/// Scan every matching session on the machine.
pub fn collect(q: &Query, book: &PriceBook) -> Result<Vec<SessionUsage>> {
    let wanted = q
        .source
        .as_deref()
        .map(|s| crate::session::get_adapter(s).map(|a| a.tool_slug().to_string()))
        .transpose()?;
    let mut jobs: Vec<(Box<dyn SessionAdapter>, SessionMetaIR)> = Vec::new();
    for adapter in adapters::available_session_adapters() {
        if wanted.as_deref().is_some_and(|w| w != adapter.tool_slug()) {
            continue;
        }
        let Ok(metas) = adapter.list_sessions() else {
            continue;
        };
        for meta in metas {
            // A file last written before the window holds nothing inside it.
            if let (Some(since), Some(path)) = (q.since, &meta.source_path)
                && let Ok(modified) = std::fs::metadata(path).and_then(|m| m.modified())
                && DateTime::<Utc>::from(modified) < since
            {
                continue;
            }
            jobs.push((
                adapters::adapter_for_tool(adapter.tool_slug()).unwrap(),
                meta,
            ));
        }
    }

    Ok(jobs
        .par_iter()
        .filter_map(|(adapter, meta)| scan_one(adapter.as_ref(), meta, book).ok())
        .collect())
}

fn scan_one(
    adapter: &dyn SessionAdapter,
    meta: &SessionMetaIR,
    book: &PriceBook,
) -> Result<SessionUsage> {
    let mut usage = match (adapter.tool_slug(), &meta.source_path) {
        ("claude-code", Some(p)) => scan::claude(p, book)?,
        ("codex", Some(p)) => scan::codex(p, book)?,
        ("gemini-cli", Some(p)) => scan::gemini(p, book)?,
        _ => scan::from_ir(&adapter.load_from_meta(meta)?),
    };
    if usage.cwd.is_none() {
        usage.cwd = meta.cwd.clone();
    }
    usage.child = meta.lineage.is_child();
    let fallback = meta.started_at;
    for r in &mut usage.requests {
        r.at = r.at.or(fallback);
    }
    for c in &mut usage.calls {
        c.at = c.at.or(fallback);
    }
    Ok(usage)
}

/// Group a working directory under its repository: worktrees count as the
/// checkout they belong to.
pub fn project_key(cwd: Option<&str>) -> String {
    let Some(cwd) = cwd else {
        return "unknown".into();
    };
    let root = ["/.worktrees/", "/.claude/worktrees/", "/.codex/worktrees/"]
        .iter()
        .find_map(|m| cwd.find(m).map(|i| &cwd[..i]))
        .unwrap_or(cwd);
    let home = crate::config::home_dir();
    match std::path::Path::new(root).strip_prefix(&home) {
        Ok(rel) if rel.as_os_str().is_empty() => "~".into(),
        Ok(rel) => format!("~/{}", rel.display()),
        Err(_) => root.to_string(),
    }
}

#[derive(Default)]
struct SplitAcc {
    sessions: HashSet<usize>,
    tokens: Tokens,
}

#[derive(Default)]
struct CallAcc {
    calls: u64,
    typed: u64,
    sessions: HashSet<usize>,
    last: Option<DateTime<Utc>>,
}

impl CallAcc {
    fn hit(&mut self, session: usize, at: Option<DateTime<Utc>>, typed: bool) {
        if typed {
            self.typed += 1;
        } else {
            self.calls += 1;
        }
        self.sessions.insert(session);
        self.last = self.last.max(at);
    }
}

/// The last segment of a skill reference: `plugin:pdf` and `dir/pdf` are `pdf`.
fn skill_base(name: &str) -> &str {
    name.rsplit([':', '/']).next().unwrap_or(name)
}

/// Fold scanned sessions into the report. `known_skills` decides which typed
/// slash commands were skills; `inventory` lists the managed resources.
pub fn aggregate(
    sessions: &[SessionUsage],
    q: &Query,
    known_skills: &HashSet<String>,
    mut inventory: Inventory,
    managed_skills: &[String],
    book: &PriceBook,
) -> Report {
    let in_window = |at: Option<DateTime<Utc>>| match at {
        Some(t) => q.since.is_none_or(|s| t >= s) && q.until.is_none_or(|u| t < u),
        None => q.since.is_none() && q.until.is_none(),
    };
    let project_filter = q.project.as_deref().map(str::to_ascii_lowercase);

    let mut seen_requests: HashSet<&str> = HashSet::new();
    let mut seen_calls: HashSet<(&str, CallKind)> = HashSet::new();
    let mut totals = Tokens::default();
    let mut active: HashSet<usize> = HashSet::new();
    let mut days: HashSet<NaiveDate> = HashSet::new();
    let mut tools_seen: HashSet<&str> = HashSet::new();
    let mut unpriced: BTreeMap<&str, ()> = BTreeMap::new();
    let mut splits: [HashMap<String, SplitAcc>; 5] = Default::default();
    let mut calls: HashMap<(CallKind, String), CallAcc> = HashMap::new();
    // A typed slash command counts as a skill when it names a known skill or
    // one the model called through its skill tool.
    let called_skills: HashSet<&str> = sessions
        .iter()
        .flat_map(|s| &s.calls)
        .filter(|c| c.kind == CallKind::Skill)
        .map(|c| skill_base(&c.name))
        .collect();
    let is_skill = |name: &str| {
        let base = skill_base(name);
        known_skills.contains(base) || called_skills.contains(base)
    };

    for (i, s) in sessions.iter().enumerate() {
        if let Some(f) = &project_filter
            && !s
                .cwd
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase()
                .contains(f)
        {
            continue;
        }
        let project = project_key(s.cwd.as_deref());
        for r in &s.requests {
            if !in_window(r.at) {
                continue;
            }
            if let Some(id) = r.id.as_deref()
                && !seen_requests.insert(id)
            {
                continue;
            }
            totals += r.tokens;
            active.insert(i);
            tools_seen.insert(&s.tool_slug);
            if !book.knows(&r.model) {
                unpriced.insert(&r.model, ());
            }
            let day = r.at.map(|t| t.date_naive());
            if let Some(d) = day {
                days.insert(d);
            }
            let keys = [
                s.tool_slug.clone(),
                r.model.clone(),
                r.effort.clone().unwrap_or_else(|| "unset".into()),
                project.clone(),
                day.map(|d| d.to_string())
                    .unwrap_or_else(|| "unknown".into()),
            ];
            for (map, key) in splits.iter_mut().zip(keys) {
                let acc = map.entry(key).or_default();
                acc.sessions.insert(i);
                acc.tokens += r.tokens;
            }
        }
        for c in &s.calls {
            if !in_window(c.at) {
                continue;
            }
            if let Some(id) = c.id.as_deref()
                && !seen_calls.insert((id, c.kind))
            {
                continue;
            }
            active.insert(i);
            tools_seen.insert(&s.tool_slug);
            if let Some(d) = c.at {
                days.insert(d.date_naive());
            }
            // A typed slash command that names a skill is a skill use.
            let (kind, typed) = match c.kind {
                CallKind::Command if is_skill(&c.name) => (CallKind::Skill, true),
                k => (k, false),
            };
            calls
                .entry((kind, c.name.clone()))
                .or_default()
                .hit(i, c.at, typed);
        }
    }

    let subagent_runs = active.iter().filter(|&&i| sessions[i].child).count();
    let used: HashSet<&str> = calls
        .keys()
        .filter(|(k, _)| *k == CallKind::Skill)
        .map(|(_, n)| skill_base(n))
        .collect();
    inventory.unused_skills = managed_skills
        .iter()
        .filter(|s| !used.contains(s.as_str()))
        .cloned()
        .collect();
    inventory.unused_skills.sort();

    let [by_tool, by_model, by_effort, by_project, by_day] = splits.map(|m| {
        let mut v: Vec<Split> = m
            .into_iter()
            .map(|(key, a)| Split {
                key,
                sessions: a.sessions.len(),
                tokens: a.tokens,
            })
            .collect();
        v.sort_by(|a, b| {
            b.tokens
                .cost_usd
                .total_cmp(&a.tokens.cost_usd)
                .then(b.tokens.total().cmp(&a.tokens.total()))
                .then(a.key.cmp(&b.key))
        });
        v
    });
    let mut by_day = by_day;
    by_day.sort_by(|a, b| a.key.cmp(&b.key));

    let mut grouped: HashMap<CallKind, Vec<CallStat>> = HashMap::new();
    for ((kind, name), a) in calls {
        grouped.entry(kind).or_default().push(CallStat {
            name,
            calls: a.calls,
            typed: (kind == CallKind::Skill).then_some(a.typed),
            sessions: a.sessions.len(),
            last_used: a.last,
        });
    }
    let mut take = |k: CallKind| {
        let mut v = grouped.remove(&k).unwrap_or_default();
        v.sort_by(|a, b| {
            (b.calls + b.typed.unwrap_or(0))
                .cmp(&(a.calls + a.typed.unwrap_or(0)))
                .then(a.name.cmp(&b.name))
        });
        v
    };

    Report {
        since: q.since,
        until: q.until,
        totals: Totals {
            sessions: active.len() - subagent_runs,
            subagent_runs,
            active_days: days.len(),
            tools: tools_seen.len(),
            tokens: totals,
            unpriced_models: unpriced.into_keys().map(str::to_owned).collect(),
        },
        by_tool,
        by_model,
        by_effort,
        by_project,
        by_day,
        skills: take(CallKind::Skill),
        agents: take(CallKind::Agent),
        mcp_servers: take(CallKind::Mcp),
        tools: take(CallKind::Tool),
        commands: take(CallKind::Command),
        inventory,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> Option<DateTime<Utc>> {
        Some(s.parse().unwrap())
    }

    fn req(id: &str, when: &str, model: &str, effort: &str, cost: f64) -> Request {
        Request {
            id: Some(id.into()),
            at: at(when),
            model: model.into(),
            effort: Some(effort.into()),
            tokens: Tokens::request(10, 0, 0, 5, 0, Some(cost)),
        }
    }

    fn call(id: &str, kind: CallKind, name: &str) -> Call {
        Call {
            id: Some(id.into()),
            at: at("2026-12-10T00:00:00Z"),
            kind,
            name: name.into(),
        }
    }

    fn sessions() -> Vec<SessionUsage> {
        vec![
            SessionUsage {
                tool_slug: "claude-code".into(),
                cwd: Some("/r/app/.worktrees/feat".into()),
                child: false,
                requests: vec![
                    req("m1", "2026-12-10T00:00:00Z", "claude-opus-5-5", "high", 1.0),
                    req("m2", "2026-12-11T00:00:00Z", "claude-opus-5-5", "low", 2.0),
                    req(
                        "old",
                        "2026-01-01T00:00:00Z",
                        "claude-opus-5-5",
                        "low",
                        50.0,
                    ),
                ],
                calls: vec![
                    call("t1", CallKind::Skill, "commit"),
                    call("u1", CallKind::Command, "land"),
                    call("u2", CallKind::Command, "clear"),
                ],
            },
            // A resumed session repeats m1 and t1.
            SessionUsage {
                tool_slug: "claude-code".into(),
                cwd: Some("/r/app".into()),
                child: false,
                requests: vec![req(
                    "m1",
                    "2026-12-10T00:00:00Z",
                    "claude-opus-5-5",
                    "high",
                    1.0,
                )],
                calls: vec![call("t1", CallKind::Skill, "commit")],
            },
            SessionUsage {
                tool_slug: "codex".into(),
                cwd: Some("/r/other".into()),
                child: true,
                requests: vec![Request {
                    id: None,
                    ..req("", "2026-12-12T00:00:00Z", "gpt-x", "medium", 0.0)
                }],
                calls: vec![],
            },
        ]
    }

    #[test]
    fn aggregate_dedups_filters_and_splits() {
        let mut s = sessions();
        s[2].requests[0].tokens = Tokens::request(10, 0, 0, 5, 0, None);
        let q = Query {
            since: at("2026-12-01T00:00:00Z"),
            ..Default::default()
        };
        let known: HashSet<String> = ["commit", "land", "pdf"].map(String::from).into();
        let managed = vec!["commit".to_string(), "pdf".to_string(), "land".to_string()];
        let r = aggregate(
            &s,
            &q,
            &known,
            Inventory::default(),
            &managed,
            &PriceBook::builtin(),
        );

        assert_eq!(r.totals.tokens.requests, 3);
        assert!((r.totals.tokens.cost_usd - 3.0).abs() < 1e-9);
        assert_eq!(r.totals.tokens.unpriced_requests, 1);
        assert_eq!(r.totals.unpriced_models, ["gpt-x"]);
        assert_eq!(r.totals.active_days, 3);
        assert_eq!(r.totals.tools, 2);
        assert_eq!((r.totals.sessions, r.totals.subagent_runs), (1, 1));

        let effort: Vec<_> = r.by_effort.iter().map(|s| s.key.as_str()).collect();
        assert_eq!(effort, ["low", "high", "medium"]);
        assert_eq!(r.by_project[0].key, "/r/app");
        assert_eq!(r.by_day.first().unwrap().key, "2026-12-10");

        let commit = r.skills.iter().find(|s| s.name == "commit").unwrap();
        assert_eq!((commit.calls, commit.typed), (1, Some(0)));
        let land = r.skills.iter().find(|s| s.name == "land").unwrap();
        assert_eq!((land.calls, land.typed), (0, Some(1)));
        assert_eq!(r.commands.len(), 1);
        assert_eq!(r.commands[0].name, "clear");
        assert_eq!(r.inventory.unused_skills, ["pdf"]);
    }

    #[test]
    fn project_filter_and_key() {
        let q = Query {
            project: Some("OTHER".into()),
            ..Default::default()
        };
        let r = aggregate(
            &sessions(),
            &q,
            &HashSet::new(),
            Inventory::default(),
            &[],
            &PriceBook::builtin(),
        );
        assert_eq!(r.totals.tokens.requests, 1);
        assert_eq!(project_key(Some("/x/.claude/worktrees/a/b")), "/x");
        assert_eq!(project_key(None), "unknown");
    }
}
