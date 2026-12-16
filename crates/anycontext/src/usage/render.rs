//! Human output for `anycontext usage`.

use chrono::{DateTime, Utc};
use console::style;

use super::{CallStat, Report, Split};

/// `1234567` -> `1.2M`.
pub fn compact(n: u64) -> String {
    let f = n as f64;
    match n {
        0..1_000 => n.to_string(),
        1_000..1_000_000 => format!("{:.1}k", f / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1}M", f / 1e6),
        _ => format!("{:.2}B", f / 1e9),
    }
}

/// `1234.5` -> `$1,234.50`.
pub fn usd(v: f64) -> String {
    let cents = (v * 100.0).round() as u64;
    let whole = (cents / 100).to_string();
    let mut grouped = String::new();
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    format!("${grouped}.{:02}", cents % 100)
}

fn ago(t: Option<DateTime<Utc>>) -> String {
    let Some(t) = t else { return "-".into() };
    let d = Utc::now() - t;
    match d.num_minutes() {
        m if m < 60 => format!("{}m ago", m.max(0)),
        m if m < 60 * 24 => format!("{}h ago", m / 60),
        m => format!("{}d ago", m / (60 * 24)),
    }
}

fn heading(title: &str, note: &str) {
    println!();
    if note.is_empty() {
        println!("{}", style(title).bold());
    } else {
        println!("{}  {}", style(title).bold(), style(note).dim());
    }
}

fn shown<T>(v: &[T], top: usize) -> &[T] {
    if top == 0 { v } else { &v[..v.len().min(top)] }
}

fn more(total: usize, top: usize) -> String {
    if top == 0 || total <= top {
        String::new()
    } else {
        format!("top {top} of {total}")
    }
}

fn splits(title: &str, label: &str, rows: &[Split], total_cost: f64, top: usize) {
    if rows.is_empty() {
        return;
    }
    heading(title, &more(rows.len(), top));
    let rows = shown(rows, top);
    let w = rows
        .iter()
        .map(|r| r.key.chars().count())
        .max()
        .unwrap_or(0)
        .max(label.len());
    println!(
        "  {}",
        style(format!(
            "{label:<w$}  {:>8}  {:>8}  {:>8}  {:>9}  {:>9}  {:>8}  {:>11}  {:>5}",
            "SESSIONS", "REQUESTS", "INPUT", "CACHE RD", "CACHE WR", "OUTPUT", "COST", "SHARE"
        ))
        .dim()
    );
    for r in rows {
        let t = &r.tokens;
        let unpriced = t.requests > 0 && t.unpriced_requests == t.requests;
        let cost = if unpriced {
            "-".to_string()
        } else {
            usd(t.cost_usd)
        };
        let share = if total_cost > 0.0 && !unpriced {
            format!("{:.0}%", t.cost_usd / total_cost * 100.0)
        } else {
            "-".into()
        };
        println!(
            "  {:<w$}  {:>8}  {:>8}  {:>8}  {:>9}  {:>9}  {:>8}  {:>11}  {:>5}",
            r.key,
            r.sessions,
            compact(t.requests),
            compact(t.input),
            compact(t.cache_read),
            compact(t.cache_write),
            compact(t.output),
            cost,
            share,
        );
    }
}

fn calls(title: &str, label: &str, rows: &[CallStat], top: usize, typed: bool) {
    if rows.is_empty() {
        return;
    }
    heading(title, &more(rows.len(), top));
    let rows = shown(rows, top);
    let w = rows
        .iter()
        .map(|r| r.name.chars().count())
        .max()
        .unwrap_or(0)
        .max(label.len());
    let typed_head = if typed { "   TYPED" } else { "" };
    println!(
        "  {}",
        style(format!(
            "{label:<w$}  {:>7}{typed_head}  {:>8}  {:>10}",
            "CALLS", "SESSIONS", "LAST USED"
        ))
        .dim()
    );
    for r in rows {
        let typed_col = match (typed, r.typed) {
            (true, Some(n)) => format!("  {n:>6}"),
            _ => String::new(),
        };
        println!(
            "  {:<w$}  {:>7}{typed_col}  {:>8}  {:>10}",
            r.name,
            r.calls,
            r.sessions,
            ago(r.last_used)
        );
    }
}

pub fn print(r: &Report, top: usize) {
    let t = &r.totals;
    let tok = &t.tokens;
    let window = match (r.since, r.until) {
        (Some(s), Some(u)) => format!("{} to {}", s.format("%Y-%m-%d"), u.format("%Y-%m-%d")),
        (Some(s), None) => format!("since {}", s.format("%Y-%m-%d")),
        (None, Some(u)) => format!("before {}", u.format("%Y-%m-%d")),
        (None, None) => "all time".into(),
    };
    println!(
        "{}  {}",
        style("Usage").bold(),
        style(format!(
            "{window} · {} sessions{} · {} active days · {} tools",
            t.sessions,
            if t.subagent_runs > 0 {
                format!(" (+{} subagent runs)", t.subagent_runs)
            } else {
                String::new()
            },
            t.active_days,
            t.tools
        ))
        .dim()
    );
    if t.sessions + t.subagent_runs == 0 {
        println!("  no sessions in this window");
    } else {
        let per = |v: f64| v / t.sessions.max(1) as f64;
        println!(
            "  {:<9} {} estimated at API prices · {} per session",
            "cost",
            style(usd(tok.cost_usd)).bold(),
            usd(per(tok.cost_usd))
        );
        if !t.unpriced_models.is_empty() {
            println!(
                "  {:<9} {}",
                "",
                style(format!(
                    "{} requests have no price: {} (add them to ~/.agents/pricing.yml)",
                    tok.unpriced_requests,
                    t.unpriced_models.join(", ")
                ))
                .yellow()
            );
        }
        println!(
            "  {:<9} {} total: input {} · cache read {} · cache write {} · output {} (thinking {})",
            "tokens",
            compact(tok.total()),
            compact(tok.input),
            compact(tok.cache_read),
            compact(tok.cache_write),
            compact(tok.output),
            compact(tok.reasoning)
        );
        let cached = tok.input + tok.cache_read + tok.cache_write;
        let hit = if cached > 0 {
            tok.cache_read as f64 / cached as f64 * 100.0
        } else {
            0.0
        };
        println!(
            "  {:<9} {} · {:.0} per session · {hit:.0}% of input served from cache",
            "requests",
            compact(tok.requests),
            per(tok.requests as f64)
        );
    }

    let cost = tok.cost_usd;
    splits("By tool", "TOOL", &r.by_tool, cost, top);
    splits("By model", "MODEL", &r.by_model, cost, top);
    splits("By effort", "EFFORT", &r.by_effort, cost, top);
    splits("By project", "PROJECT", &r.by_project, cost, top);
    calls("Skills", "SKILL", &r.skills, top, true);
    calls("Subagents", "AGENT", &r.agents, top, false);
    calls("MCP servers", "SERVER", &r.mcp_servers, top, false);
    calls("Tools", "TOOL", &r.tools, top, false);
    calls("Slash commands", "COMMAND", &r.commands, top, false);

    let inv = &r.inventory;
    heading("Inventory", "managed by anycontext");
    println!(
        "  skills {} · agents {} · memories {} · plans {} · MCP servers {} · profiles {}",
        inv.skills, inv.agents, inv.memories, inv.plans, inv.mcp_servers, inv.profiles
    );
    println!(
        "  project configs {} · instruction files {} · unmanaged {}",
        inv.project_configs, inv.instruction_files, inv.unmanaged
    );
    if !inv.unused_skills.is_empty() {
        let list = shown(&inv.unused_skills, top.max(1).saturating_mul(2));
        let rest = inv.unused_skills.len() - list.len();
        let tail = if rest > 0 {
            format!(" and {rest} more")
        } else {
            String::new()
        };
        println!(
            "  {} {}{tail}",
            style(format!("unused skills ({}):", inv.unused_skills.len())).yellow(),
            list.join(", ")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers() {
        assert_eq!(compact(999), "999");
        assert_eq!(compact(1_240), "1.2k");
        assert_eq!(compact(3_400_000), "3.4M");
        assert_eq!(usd(0.004), "$0.00");
        assert_eq!(usd(1234.5), "$1,234.50");
        assert_eq!(usd(1_000_000.0), "$1,000,000.00");
    }
}
