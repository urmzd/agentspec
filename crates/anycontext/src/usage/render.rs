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

/// Columns to lay out in: the terminal width, at most 100. One column stays
/// free so a full line never triggers the terminal's own wrap.
fn width() -> usize {
    console::Term::stdout()
        .size_checked()
        .map(|(_, cols)| cols as usize)
        .unwrap_or(101)
        .clamp(50, 101)
        - 1
}

/// Shorten to `w` characters, ending in `…` when cut.
fn trunc(s: &str, w: usize) -> String {
    if s.chars().count() <= w {
        return s.to_string();
    }
    let mut out: String = s.chars().take(w.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// A horizontal bar `w` cells wide, filled to `frac` in half cells. Thin
/// line glyphs keep the rows of a table apart.
fn bar(frac: f64, w: usize) -> String {
    let halves = (frac.clamp(0.0, 1.0) * (w * 2) as f64).round() as usize;
    let mut filled = "━".repeat(halves / 2);
    if halves % 2 == 1 {
        filled.push('╸');
    }
    let used = filled.chars().count();
    format!(
        "{}{}",
        style(filled).green(),
        style("─".repeat(w - used)).black().bright()
    )
}

/// One block character per value, scaled to the largest.
fn sparkline(values: &[f64]) -> String {
    const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let max = values.iter().cloned().fold(0.0, f64::max);
    values
        .iter()
        .map(|&v| {
            if v <= 0.0 || max <= 0.0 {
                style('·'.to_string()).black().bright().to_string()
            } else {
                let i = ((v / max) * 7.0).round() as usize;
                style(LEVELS[i.min(7)].to_string()).green().to_string()
            }
        })
        .collect()
}

fn heading(title: &str, note: &str) {
    println!();
    if note.is_empty() {
        println!("  {}", style(title).bold().underlined());
    } else {
        println!(
            "  {}  {}",
            style(title).bold().underlined(),
            style(note).dim()
        );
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

/// The grid for the whole report: the longest key shown in any table, kept
/// between 8 and 28, and the bar width the widest table leaves room for.
fn grid(r: &Report, top: usize, cols: usize) -> Grid {
    let split_keys = [&r.by_tool, &r.by_model, &r.by_effort, &r.by_project]
        .into_iter()
        .flat_map(|v| shown(v, top).iter().map(|s| s.key.chars().count()));
    let call_keys = [&r.skills, &r.agents, &r.mcp_servers, &r.tools, &r.commands]
        .into_iter()
        .flat_map(|v| shown(v, top).iter().map(|c| c.name.chars().count()));
    let key = split_keys.chain(call_keys).max().unwrap_or(0).clamp(8, 28);
    // The split table is the widest: indent, key, bar and 47 columns of
    // share, cost, tokens, requests and sessions. Narrow terminals shrink
    // the bar first, then the key.
    const FIXED: usize = 2 + 2 + 47;
    let bar = cols.saturating_sub(FIXED + key).clamp(6, 20);
    let key = key.min(cols.saturating_sub(FIXED + bar)).max(8);
    Grid { key, bar }
}

/// Column widths every table shares, so bars line up down the page.
#[derive(Clone, Copy)]
struct Grid {
    key: usize,
    bar: usize,
}

fn splits(g: Grid, title: &str, label: &str, rows: &[Split], total_cost: f64, top: usize) {
    if rows.is_empty() {
        return;
    }
    heading(title, &more(rows.len(), top));
    let rows = shown(rows, top);
    let (kw, bw) = (g.key, g.bar);
    println!(
        "  {}",
        style(format!(
            "{label:<kw$}  {:<bw$}  {:>4}  {:>10}  {:>7}  {:>6}  {:>8}",
            if bw >= 13 { "SHARE OF COST" } else { "SHARE" },
            "",
            "COST",
            "TOKENS",
            "REQS",
            "SESSIONS"
        ))
        .dim()
    );
    for r in rows {
        let t = &r.tokens;
        let unpriced = t.requests > 0 && t.unpriced_requests == t.requests;
        let frac = if total_cost > 0.0 && !unpriced {
            t.cost_usd / total_cost
        } else {
            0.0
        };
        let (share, cost) = if unpriced {
            ("-".to_string(), "-".to_string())
        } else {
            (format!("{:.0}%", frac * 100.0), usd(t.cost_usd))
        };
        println!(
            "  {:<kw$}  {}  {:>4}  {:>10}  {:>7}  {:>6}  {:>8}",
            trunc(&r.key, kw),
            bar(frac, bw),
            share,
            cost,
            compact(t.total()),
            compact(t.requests),
            r.sessions,
        );
    }
}

fn calls(g: Grid, title: &str, label: &str, rows: &[CallStat], top: usize, note: &str) {
    if rows.is_empty() {
        return;
    }
    let mut notes = vec![more(rows.len(), top)];
    notes.push(note.to_string());
    notes.retain(|n| !n.is_empty());
    heading(title, &notes.join(" · "));
    let typed = rows.iter().any(|r| r.typed.is_some());
    let rows = shown(rows, top);
    let uses = |r: &CallStat| r.calls + r.typed.unwrap_or(0);
    let max = rows.iter().map(uses).max().unwrap_or(1).max(1) as f64;
    let (kw, bw) = (g.key, g.bar);
    let typed_head = if typed {
        format!("  {:>5}", "TYPED")
    } else {
        String::new()
    };
    println!(
        "  {}",
        style(format!(
            "{label:<kw$}  {:<bw$}  {:>6}{typed_head}  {:>8}  {:>9}",
            "USES", "CALLS", "SESSIONS", "LAST USED"
        ))
        .dim()
    );
    for r in rows {
        let typed_col = match r.typed {
            Some(n) if typed => format!("  {n:>5}"),
            _ => String::new(),
        };
        println!(
            "  {:<kw$}  {}  {:>6}{typed_col}  {:>8}  {:>9}",
            trunc(&r.name, kw),
            bar(uses(r) as f64 / max, bw),
            r.calls,
            r.sessions,
            ago(r.last_used)
        );
    }
}

/// Cost per day across the window, merged into buckets when the window has
/// more days than fit on one line. Falls back to tokens when nothing is priced.
fn activity(r: &Report, cols: usize) {
    use chrono::{Days, NaiveDate};
    let parsed: Vec<(NaiveDate, f64, u64)> = r
        .by_day
        .iter()
        .filter_map(|s| {
            let d = NaiveDate::parse_from_str(&s.key, "%Y-%m-%d").ok()?;
            Some((d, s.tokens.cost_usd, s.tokens.total()))
        })
        .collect();
    let (Some(first), Some(last)) = (parsed.first(), parsed.last()) else {
        return;
    };
    let start = r
        .since
        .map(|t| t.date_naive())
        .unwrap_or(first.0)
        .min(first.0);
    let end = r
        .until
        .map(|t| t.date_naive())
        .unwrap_or_else(|| Utc::now().date_naive())
        .max(last.0);
    let days = (end - start).num_days().max(0) as usize + 1;
    let by_cost = parsed.iter().any(|p| p.1 > 0.0);
    let mut daily = vec![0.0; days];
    for (d, cost, tokens) in &parsed {
        let i = (*d - start).num_days() as usize;
        if i < days {
            daily[i] = if by_cost { *cost } else { *tokens as f64 };
        }
    }
    let fit = cols.saturating_sub(36).max(20);
    let per = days.div_ceil(fit);
    let mut buckets: Vec<f64> = daily.chunks(per).map(|c| c.iter().sum()).collect();
    // Short windows get two cells per bucket so the line is easier to read.
    if buckets.len() * 2 <= fit {
        buckets = buckets.iter().flat_map(|&v| [v, v]).collect();
    }
    let (peak_i, peak) =
        daily.iter().enumerate().fold(
            (0, 0.0),
            |acc, (i, &v)| if v > acc.1 { (i, v) } else { acc },
        );
    let peak_day = start + Days::new(peak_i as u64);
    let what = if by_cost { "cost" } else { "tokens" };
    let unit = if per == 1 {
        "day".to_string()
    } else {
        format!("{per} days")
    };
    let peak_text = if by_cost {
        usd(peak)
    } else {
        compact(peak as u64)
    };

    println!();
    println!(
        "  {}  {}",
        style(format!("{what} per {unit}")).dim(),
        style(format!(
            "{} to {} · peak {peak_text} on {}",
            start.format("%b %d"),
            end.format("%b %d"),
            peak_day.format("%b %d")
        ))
        .dim()
    );
    println!("  {}", sparkline(&buckets));
}

/// Words joined with `sep`, wrapped to `cols` and indented by `indent`.
fn wrap(words: &[String], sep: &str, cols: usize, indent: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for w in words {
        let line = lines.last_mut().unwrap();
        let len = |s: &str| s.chars().count();
        let add = if line.is_empty() {
            len(w)
        } else {
            len(sep) + len(w)
        };
        if !line.is_empty() && indent + len(line) + add > cols {
            lines.push(w.clone());
        } else {
            if !line.is_empty() {
                line.push_str(sep);
            }
            line.push_str(w);
        }
    }
    lines
}

pub fn print(r: &Report, top: usize) {
    let cols = width();
    let t = &r.totals;
    let tok = &t.tokens;
    let window = match (r.since, r.until) {
        (Some(s), Some(u)) => format!("{} to {}", s.format("%Y-%m-%d"), u.format("%Y-%m-%d")),
        (Some(s), None) => format!("since {}", s.format("%Y-%m-%d")),
        (None, Some(u)) => format!("before {}", u.format("%Y-%m-%d")),
        (None, None) => "all time".into(),
    };
    let tools: Vec<&str> = r.by_tool.iter().map(|s| s.key.as_str()).collect();
    println!();
    println!(
        "  {}  {}",
        style("Usage").bold().underlined(),
        style(if tools.is_empty() {
            window
        } else {
            let subs = if t.subagent_runs > 0 {
                format!(" · {} subagent runs", compact(t.subagent_runs as u64))
            } else {
                String::new()
            };
            format!(
                "{window} · {} active days{subs} · {}",
                t.active_days,
                tools.join(", ")
            )
        })
        .dim()
    );
    if t.sessions + t.subagent_runs == 0 {
        println!();
        println!("  No sessions in this window. Try a wider one with --since 90d or --since all.");
        return;
    }

    // Headline figures: value on top, label underneath.
    let cached = tok.input + tok.cache_read + tok.cache_write;
    let hit = if cached > 0 {
        tok.cache_read as f64 / cached as f64 * 100.0
    } else {
        0.0
    };
    let tiles = [
        (usd(tok.cost_usd), "est. cost".to_string()),
        (
            usd(tok.cost_usd / t.sessions.max(1) as f64),
            "per session".to_string(),
        ),
        (compact(tok.total()), "tokens".to_string()),
        (compact(tok.requests), "requests".to_string()),
        (t.sessions.to_string(), "sessions".to_string()),
        (format!("{hit:.0}%"), "from cache".to_string()),
    ];
    let tw = (cols.saturating_sub(2) / tiles.len()).clamp(12, 18);
    println!();
    let values: String = tiles
        .iter()
        .map(|(v, _)| format!("{}", style(format!("{v:<tw$}")).bold()))
        .collect();
    let labels: String = tiles
        .iter()
        .map(|(_, l)| format!("{}", style(format!("{:<tw$}", trunc(l, tw - 1))).dim()))
        .collect();
    println!("  {values}");
    println!("  {labels}");
    println!();
    let parts = [
        ("input", tok.input),
        ("cache read", tok.cache_read),
        ("cache write", tok.cache_write),
        ("output", tok.output),
        ("thinking", tok.reasoning),
    ]
    .map(|(what, n)| format!("{what} {}", compact(n)));
    for line in wrap(&parts, " · ", cols, 2) {
        println!("  {}", style(line).dim());
    }
    if !t.unpriced_models.is_empty() {
        let text = format!(
            "! {} requests have no price ({}). Add them to ~/.agents/pricing.yml.",
            compact(tok.unpriced_requests),
            t.unpriced_models.join(", ")
        );
        let words: Vec<String> = text.split(' ').map(str::to_owned).collect();
        for line in wrap(&words, " ", cols, 2) {
            println!("  {}", style(line).yellow());
        }
    }
    activity(r, cols);

    let cost = tok.cost_usd;
    let g = grid(r, top, cols);
    splits(g, "By tool", "TOOL", &r.by_tool, cost, top);
    splits(g, "By model", "MODEL", &r.by_model, cost, top);
    splits(g, "By effort", "EFFORT", &r.by_effort, cost, top);
    splits(g, "By project", "PROJECT", &r.by_project, cost, top);
    let unused = r.inventory.unused_skills.len();
    let skills_note = if unused > 0 {
        format!("{unused} managed skills unused")
    } else {
        String::new()
    };
    calls(g, "Skills", "SKILL", &r.skills, top, &skills_note);
    calls(g, "Subagents", "AGENT", &r.agents, top, "");
    calls(g, "MCP servers", "SERVER", &r.mcp_servers, top, "");
    calls(g, "Tools", "TOOL", &r.tools, top, "");
    calls(g, "Slash commands", "COMMAND", &r.commands, top, "");

    let inv = &r.inventory;
    heading("Inventory", "managed by anycontext");
    let items = [
        (inv.skills, "skills"),
        (inv.agents, "agents"),
        (inv.memories, "memories"),
        (inv.plans, "plans"),
        (inv.mcp_servers, "MCP servers"),
        (inv.profiles, "profiles"),
        (inv.project_configs, "project configs"),
        (inv.instruction_files, "instruction files"),
        (inv.unmanaged, "unmanaged"),
    ];
    // Lay out on plain text, then color: escape codes have no width.
    let plain: Vec<String> = items.iter().map(|(n, w)| format!("● {n} {w}")).collect();
    let mut i = 0;
    for line in wrap(&plain, "   ", cols, 2) {
        let count = line.matches('●').count();
        let styled: Vec<String> = items[i..i + count]
            .iter()
            .map(|&(n, what)| {
                let text = format!("{n} {what}");
                if n == 0 {
                    format!("{} {}", style("○").dim(), style(text).dim())
                } else {
                    format!("{} {}", style("●").green(), text)
                }
            })
            .collect();
        println!("  {}", styled.join("   "));
        i += count;
    }
    if !inv.unused_skills.is_empty() {
        let limit = if top == 0 { usize::MAX } else { top * 3 };
        let mut names: Vec<String> = inv.unused_skills.iter().take(limit).cloned().collect();
        let rest = inv.unused_skills.len() - names.len();
        if rest > 0 {
            names.push(format!("and {rest} more"));
        }
        println!();
        println!(
            "  {}",
            style(format!("Unused skills ({})", inv.unused_skills.len())).yellow()
        );
        for line in wrap(&names, ", ", cols, 2) {
            println!("  {}", style(line).dim());
        }
    }
    println!();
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

    #[test]
    fn bars_and_wrapping() {
        console::set_colors_enabled(false);
        assert_eq!(bar(0.5, 4), "━━──");
        assert_eq!(bar(1.0, 3), "━━━");
        assert_eq!(bar(0.0, 2), "──");
        assert_eq!(bar(0.25, 2), "╸─");
        assert_eq!(trunc("abcdef", 4), "abc…");
        let words: Vec<String> = ["aaaa", "bbbb", "cccc"].map(String::from).into();
        assert_eq!(wrap(&words, ", ", 12, 2), ["aaaa, bbbb", "cccc"]);
    }
}
