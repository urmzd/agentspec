//! Read token usage and tool calls out of each tool's raw session files.
//!
//! The session IR keeps messages, not usage, so these scanners read the vendor
//! files directly. Each one turns a file into [`SessionUsage`]: one
//! [`Request`] per model call and one [`Call`] per tool call.

use std::io::BufRead;
use std::path::Path;
use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use regex::Regex;
use serde_json::Value;

use super::pricing::{Billable, PriceBook};
use super::{Call, CallKind, Request, SessionUsage, Tokens};
use crate::error::Result;
use crate::session::ir::{ContentBlockIR, SessionIR};

fn timestamp(v: &Value) -> Option<DateTime<Utc>> {
    v.as_str().and_then(|t| t.parse::<DateTime<Utc>>().ok())
}

fn u(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

/// Turn one tool call into the calls the report counts: the tool itself, plus
/// the skill, subagent or MCP server it stands for.
pub(crate) fn classify(
    id: Option<&str>,
    at: Option<DateTime<Utc>>,
    name: &str,
    input: &Value,
    infer_skill_reads: bool,
    out: &mut Vec<Call>,
) {
    let call = |kind, name: &str| Call {
        id: id.map(str::to_owned),
        at,
        kind,
        name: name.to_string(),
    };
    let s = |key: &str| input.get(key).and_then(Value::as_str);

    if let Some(rest) = name.strip_prefix("mcp__") {
        let server = rest.split("__").next().unwrap_or(rest);
        out.push(call(CallKind::Mcp, server));
        return;
    }
    out.push(call(CallKind::Tool, name));
    match name {
        "Skill" | "activate_skill" => {
            if let Some(skill) = s("skill").or_else(|| s("name")).or_else(|| s("command")) {
                out.push(call(CallKind::Skill, skill.trim_start_matches('/')));
            }
        }
        "Agent" | "Task" => {
            let agent = s("subagent_type").unwrap_or("general-purpose");
            out.push(call(CallKind::Agent, agent));
        }
        "spawn_agent" => {
            let agent = s("agent_type")
                .or_else(|| s("agent"))
                .or_else(|| s("role"))
                .unwrap_or("subagent");
            out.push(call(CallKind::Agent, agent));
        }
        _ if infer_skill_reads => {
            // Tools without a skill tool load a skill by reading its SKILL.md.
            let text = match input {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            for skill in skill_reads(&text) {
                out.push(call(CallKind::Skill, skill));
            }
        }
        _ => {}
    }
}

static SKILL_READ: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"skills/([A-Za-z0-9._:-]+)/SKILL\.md").unwrap());

fn skill_reads(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = SKILL_READ
        .captures_iter(text)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

static SLASH_COMMAND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<command-name>/?([^<\s]+)</command-name>").unwrap());

fn new_usage(tool_slug: &str) -> SessionUsage {
    SessionUsage {
        tool_slug: tool_slug.to_string(),
        ..Default::default()
    }
}

/// Claude Code: `~/.claude/projects/<project>/<session>.jsonl`.
///
/// Claude Code writes one line per content block, each carrying the whole
/// message's usage, and a resumed session copies earlier lines into its new
/// file. Every request keeps its message id so the report counts it once.
pub fn claude(path: &Path, book: &PriceBook) -> Result<SessionUsage> {
    let mut out = new_usage("claude-code");
    let reader = std::io::BufReader::new(std::fs::File::open(path)?);
    let mut last_id: Option<String> = None;

    for line in reader.lines() {
        let Ok(line) = line else { continue };
        // Skip the many bookkeeping lines without parsing them.
        if !line.contains("\"assistant\"") && !line.contains("<command-name>") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if out.cwd.is_none() {
            out.cwd = v["cwd"].as_str().map(str::to_owned);
        }
        let at = timestamp(&v["timestamp"]);
        match v["type"].as_str() {
            Some("assistant") => {
                let msg = &v["message"];
                let id = msg["id"]
                    .as_str()
                    .or_else(|| v["requestId"].as_str())
                    .map(str::to_owned);
                let usage = &msg["usage"];
                let model = msg["model"].as_str().unwrap_or("unknown");
                if usage.is_object() && model != "<synthetic>" && id != last_id {
                    let cw_total = u(&usage["cache_creation_input_tokens"]);
                    let cc = &usage["cache_creation"];
                    let (cw5m, cw1h) = if cc.is_object() {
                        (
                            u(&cc["ephemeral_5m_input_tokens"]),
                            u(&cc["ephemeral_1h_input_tokens"]),
                        )
                    } else {
                        (cw_total, 0)
                    };
                    let b = Billable {
                        input: u(&usage["input_tokens"]),
                        cache_read: u(&usage["cache_read_input_tokens"]),
                        cache_write_5m: cw5m,
                        cache_write_1h: cw1h,
                        output: u(&usage["output_tokens"]),
                        web_searches: u(&usage["server_tool_use"]["web_search_requests"]),
                        fast: usage["speed"].as_str() == Some("fast"),
                        geo_us: usage["inference_geo"].as_str() == Some("us"),
                    };
                    let tokens = Tokens::request(
                        b.input,
                        b.cache_read,
                        cw5m + cw1h,
                        b.output,
                        u(&usage["output_tokens_details"]["thinking_tokens"]),
                        book.cost(model, &b),
                    );
                    if tokens.total() > 0 {
                        out.requests.push(Request {
                            id: id.clone(),
                            at,
                            model: model.to_string(),
                            effort: v["effort"].as_str().map(str::to_owned),
                            tokens,
                        });
                    }
                    last_id = id;
                }
                if let Some(blocks) = msg["content"].as_array() {
                    for b in blocks.iter().filter(|b| b["type"] == "tool_use") {
                        let name = b["name"].as_str().unwrap_or("unknown");
                        classify(
                            b["id"].as_str(),
                            at,
                            name,
                            &b["input"],
                            false,
                            &mut out.calls,
                        );
                    }
                }
            }
            Some("user") => {
                let text = match &v["message"]["content"] {
                    Value::String(s) => s.clone(),
                    Value::Array(blocks) => blocks
                        .iter()
                        .filter_map(|b| b["text"].as_str())
                        .collect::<Vec<_>>()
                        .join("\n"),
                    _ => continue,
                };
                for cap in SLASH_COMMAND.captures_iter(&text) {
                    out.calls.push(Call {
                        id: v["uuid"].as_str().map(str::to_owned),
                        at,
                        kind: CallKind::Command,
                        name: cap[1].to_string(),
                    });
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Codex CLI: `~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl`.
///
/// `token_count` events carry a running total; each request is the growth of
/// that total, charged to the model and effort of the current turn.
pub fn codex(path: &Path, book: &PriceBook) -> Result<SessionUsage> {
    let mut out = new_usage("codex");
    let reader = std::io::BufReader::new(std::fs::File::open(path)?);
    let mut model = String::from("unknown");
    let mut effort: Option<String> = None;
    let mut prev = [0u64; 5];

    for line in reader.lines() {
        let Ok(line) = line else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let at = timestamp(&v["timestamp"]);
        let p = &v["payload"];
        match (v["type"].as_str(), p["type"].as_str()) {
            (Some("session_meta"), _) => {
                out.cwd = p["cwd"].as_str().map(str::to_owned);
            }
            (Some("turn_context"), _) => {
                if let Some(m) = p["model"].as_str() {
                    model = m.to_string();
                }
                effort = p["effort"]
                    .as_str()
                    .or_else(|| p["reasoning_effort"].as_str())
                    .map(str::to_owned);
                if out.cwd.is_none() {
                    out.cwd = p["cwd"].as_str().map(str::to_owned);
                }
            }
            (_, Some("token_count")) => {
                let t = &p["info"]["total_token_usage"];
                if !t.is_object() {
                    continue;
                }
                let now = [
                    u(&t["input_tokens"]),
                    u(&t["cached_input_tokens"]),
                    u(&t["cache_write_input_tokens"]),
                    u(&t["output_tokens"]),
                    u(&t["reasoning_output_tokens"]),
                ];
                // A smaller total means the counter restarted.
                let base = if now[0] < prev[0] { [0; 5] } else { prev };
                let d: Vec<u64> = now
                    .iter()
                    .zip(base)
                    .map(|(a, b)| a.saturating_sub(b))
                    .collect();
                prev = now;
                if d[0] == 0 && d[3] == 0 {
                    continue;
                }
                // OpenAI counts cached tokens inside input_tokens.
                let input = d[0].saturating_sub(d[1]).saturating_sub(d[2]);
                let b = Billable {
                    input,
                    cache_read: d[1],
                    cache_write_5m: d[2],
                    output: d[3],
                    ..Default::default()
                };
                out.requests.push(Request {
                    id: None,
                    at,
                    model: model.clone(),
                    effort: effort.clone(),
                    tokens: Tokens::request(input, d[1], d[2], d[3], d[4], book.cost(&model, &b)),
                });
            }
            (Some("response_item"), Some(kind @ ("function_call" | "custom_tool_call"))) => {
                let name = p["name"].as_str().unwrap_or("unknown");
                let raw = if kind == "function_call" {
                    &p["arguments"]
                } else {
                    &p["input"]
                };
                let input = raw
                    .as_str()
                    .and_then(|s| serde_json::from_str::<Value>(s).ok())
                    .unwrap_or_else(|| raw.clone());
                classify(
                    p["call_id"].as_str(),
                    at,
                    name,
                    &input,
                    true,
                    &mut out.calls,
                );
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Gemini CLI: `~/.gemini/tmp/<project>/chats/session-*.json`.
pub fn gemini(path: &Path, book: &PriceBook) -> Result<SessionUsage> {
    let mut out = new_usage("gemini-cli");
    let doc: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let Some(messages) = doc["messages"].as_array() else {
        return Ok(out);
    };
    for m in messages.iter().filter(|m| m["type"] == "gemini") {
        let at = timestamp(&m["timestamp"]);
        let t = &m["tokens"];
        if t.is_object() {
            let model = m["model"].as_str().unwrap_or("unknown");
            // Gemini counts cached tokens inside input, and thoughts apart from
            // output; both are billed as output.
            let cached = u(&t["cached"]);
            let input = (u(&t["input"]) + u(&t["tool"])).saturating_sub(cached);
            let thoughts = u(&t["thoughts"]);
            let output = u(&t["output"]) + thoughts;
            let b = Billable {
                input,
                cache_read: cached,
                output,
                ..Default::default()
            };
            out.requests.push(Request {
                id: m["id"].as_str().map(str::to_owned),
                at,
                model: model.to_string(),
                effort: None,
                tokens: Tokens::request(input, cached, 0, output, thoughts, book.cost(model, &b)),
            });
        }
        for c in m["toolCalls"].as_array().into_iter().flatten() {
            let name = c["name"].as_str().unwrap_or("unknown");
            classify(c["id"].as_str(), at, name, &c["args"], true, &mut out.calls);
        }
    }
    Ok(out)
}

/// Any tool without a raw scanner: tool calls from the session IR, no tokens.
pub fn from_ir(session: &SessionIR) -> SessionUsage {
    let mut out = new_usage(&session.tool_slug);
    out.cwd = session.cwd.clone();
    for m in &session.messages {
        for block in &m.content {
            if let ContentBlockIR::ToolUse { name, input, id } = block {
                let input = serde_json::from_str::<Value>(input)
                    .unwrap_or_else(|_| Value::String(input.clone()));
                classify(
                    id.as_deref(),
                    m.timestamp,
                    name,
                    &input,
                    true,
                    &mut out.calls,
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write(lines: &[&str]) -> tempfile::NamedTempFile {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        for l in lines {
            writeln!(f, "{l}").unwrap();
        }
        f
    }

    fn names(calls: &[Call], kind: CallKind) -> Vec<&str> {
        calls
            .iter()
            .filter(|c| c.kind == kind)
            .map(|c| c.name.as_str())
            .collect()
    }

    #[test]
    fn claude_counts_a_message_once_and_reads_effort() {
        let usage = r#""usage":{"input_tokens":10,"cache_read_input_tokens":1000,"cache_creation_input_tokens":500,"cache_creation":{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":500},"output_tokens":200,"output_tokens_details":{"thinking_tokens":50}}"#;
        let a = format!(
            r#"{{"type":"assistant","effort":"xhigh","cwd":"/w","timestamp":"2026-12-01T00:00:00Z","message":{{"id":"msg_1","model":"claude-opus-5-5","content":[{{"type":"text","text":"hi"}}],{usage}}}}}"#
        );
        let b = format!(
            r#"{{"type":"assistant","effort":"xhigh","timestamp":"2026-12-01T00:00:01Z","message":{{"id":"msg_1","model":"claude-opus-5-5","content":[{{"type":"tool_use","id":"t1","name":"Skill","input":{{"skill":"commit"}}}},{{"type":"tool_use","id":"t2","name":"mcp__slack__send","input":{{}}}},{{"type":"tool_use","id":"t3","name":"Agent","input":{{"subagent_type":"Explore"}}}}],{usage}}}}}"#
        );
        let cmd = r#"{"type":"user","uuid":"u1","timestamp":"2026-12-01T00:00:02Z","message":{"content":"<command-name>/land</command-name>"}}"#;
        let f = write(&[&a, &b, cmd]);
        let s = claude(f.path(), &PriceBook::builtin()).unwrap();

        assert_eq!(s.cwd.as_deref(), Some("/w"));
        assert_eq!(s.requests.len(), 1);
        let r = &s.requests[0];
        assert_eq!(r.effort.as_deref(), Some("xhigh"));
        assert_eq!(r.tokens.cache_write, 500);
        assert_eq!(r.tokens.reasoning, 50);
        // 10*4 + 1000*0.2 + 500*8 + 200*20, per million.
        let want = (40.0 + 200.0 + 4000.0 + 4000.0) / 1e6;
        assert!((r.tokens.cost_usd - want).abs() < 1e-12);
        assert_eq!(names(&s.calls, CallKind::Skill), ["commit"]);
        assert_eq!(names(&s.calls, CallKind::Mcp), ["slack"]);
        assert_eq!(names(&s.calls, CallKind::Agent), ["Explore"]);
        assert_eq!(names(&s.calls, CallKind::Command), ["land"]);
        assert_eq!(names(&s.calls, CallKind::Tool), ["Skill", "Agent"]);
    }

    #[test]
    fn codex_charges_growth_to_the_current_turn() {
        let f = write(&[
            r#"{"type":"session_meta","payload":{"cwd":"/c"}}"#,
            r#"{"type":"turn_context","payload":{"model":"gpt-x","effort":"high"}}"#,
            r#"{"type":"event_msg","timestamp":"2026-12-01T00:00:00Z","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":100,"cached_input_tokens":60,"output_tokens":10,"reasoning_output_tokens":4}}}}"#,
            r#"{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":100,"cached_input_tokens":60,"output_tokens":10,"reasoning_output_tokens":4}}}}"#,
            r#"{"type":"turn_context","payload":{"model":"gpt-x","effort":"low"}}"#,
            r#"{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":250,"cached_input_tokens":160,"output_tokens":30,"reasoning_output_tokens":4}}}}"#,
            r#"{"type":"response_item","payload":{"type":"function_call","name":"exec","call_id":"c1","arguments":"{\"cmd\":\"cat ~/.agents/skills/style-brand/SKILL.md\"}"}}"#,
        ]);
        let s = codex(f.path(), &PriceBook::builtin()).unwrap();
        assert_eq!(s.cwd.as_deref(), Some("/c"));
        assert_eq!(s.requests.len(), 2);
        assert_eq!(s.requests[0].effort.as_deref(), Some("high"));
        assert_eq!(s.requests[0].tokens.input, 40);
        assert_eq!(s.requests[0].tokens.cache_read, 60);
        assert_eq!(s.requests[1].effort.as_deref(), Some("low"));
        assert_eq!(s.requests[1].tokens.input, 50);
        assert_eq!(s.requests[1].tokens.output, 20);
        assert_eq!(s.requests[1].tokens.unpriced_requests, 1);
        assert_eq!(names(&s.calls, CallKind::Skill), ["style-brand"]);
    }

    #[test]
    fn gemini_splits_cached_input_and_bills_thoughts() {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        write!(
            f,
            r#"{{"messages":[{{"type":"user"}},{{"id":"g1","type":"gemini","model":"gemini-3","timestamp":"2026-12-01T00:00:00Z","tokens":{{"input":1000,"output":10,"cached":800,"thoughts":5,"tool":0}},"toolCalls":[{{"id":"x","name":"activate_skill","args":{{"name":"pdf"}}}}]}}]}}"#
        )
        .unwrap();
        let s = gemini(f.path(), &PriceBook::builtin()).unwrap();
        let t = &s.requests[0].tokens;
        assert_eq!(
            (t.input, t.cache_read, t.output, t.reasoning),
            (200, 800, 15, 5)
        );
        assert_eq!(names(&s.calls, CallKind::Skill), ["pdf"]);
    }
}
