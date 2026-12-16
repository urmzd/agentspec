use crate::error::{AppError, Result};
use crate::session::adapter::SessionAdapter;
use crate::session::ir::*;
use chrono::{DateTime, Utc};
use std::fs;
use std::io::BufRead;
use std::path::{Path, PathBuf};

pub struct CodexSessionAdapter;

fn sessions_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| AppError::Other("No home directory".into()))?;
    let dir = home.join(".codex").join("sessions");
    if !dir.exists() && !dir.with_file_name("archived_sessions").exists() {
        return Err(AppError::Other(format!(
            "Codex sessions directory not found: {}",
            dir.display()
        )));
    }
    Ok(dir)
}

fn find_all_session_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    // Iterative traversal with depth limit to avoid stack overflow on deep trees.
    let mut stack: Vec<(PathBuf, u32)> = vec![
        (dir.to_path_buf(), 0),
        (dir.with_file_name("archived_sessions"), 0),
    ];
    const MAX_DEPTH: u32 = 8;

    while let Some((current, depth)) = stack.pop() {
        let entries = match fs::read_dir(&current) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_symlink() {
                continue;
            }
            if path.is_dir() && depth < MAX_DEPTH {
                stack.push((path, depth + 1));
            } else if path.to_string_lossy().ends_with(".jsonl.zst")
                || path.extension().is_some_and(|e| e == "jsonl")
            {
                files.push(path);
            }
        }
    }

    files.sort_by(|a, b| b.cmp(a));
    Ok(files)
}

pub(crate) fn extract_session_id_from_filename(path: &Path) -> String {
    let plain = path.with_extension("");
    let path = if path.extension().is_some_and(|e| e == "zst") {
        &plain
    } else {
        path
    };
    let stem = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    if let Some(idx) = stem.find("rollout-") {
        let after = &stem[idx + 8..];
        if after.len() > 20 {
            return after[20..].to_string();
        }
    }
    stem
}

pub(crate) fn parse_session_file(path: &Path) -> Result<SessionIR> {
    let content = std::io::BufReader::new(crate::session::archive::reader(path)?);
    let mut messages = Vec::new();
    let mut cwd = None;
    let mut started_at = None;
    let mut first_prompt = None;
    let mut session_id = extract_session_id_from_filename(path);

    let mut own_meta = false;
    let mut child_path = None;
    for line in content.lines() {
        let line = line?;
        let v: serde_json::Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let entry_type = v.get("type").and_then(|t| t.as_str()).unwrap_or("");
        let timestamp = v
            .get("timestamp")
            .and_then(|t| t.as_str())
            .and_then(|t| t.parse::<DateTime<Utc>>().ok());

        match entry_type {
            // Forked history can include the parent's entire session header.
            "session_meta" if !own_meta => {
                own_meta = true;
                let lineage = Lineage::codex(&v["payload"]);
                if lineage.is_child() {
                    child_path = lineage.agent_path;
                }
                let payload = &v["payload"];
                if let Some(id) = payload.get("id").and_then(|i| i.as_str()) {
                    session_id = id.to_string();
                }
                if let Some(c) = payload.get("cwd").and_then(|c| c.as_str()) {
                    cwd = Some(c.to_string());
                }
                if let Some(ts) = payload.get("timestamp").and_then(|t| t.as_str()) {
                    started_at = ts.parse::<DateTime<Utc>>().ok();
                }
            }
            "response_item" => {
                let payload = &v["payload"];
                let item_type = payload.get("type").and_then(|t| t.as_str()).unwrap_or("");

                match item_type {
                    "agent_message" => {
                        // The first handoff addressed to this child marks the end
                        // of copied context. Keep that context in the raw trace.
                        if child_path.is_some()
                            && payload["recipient"].as_str() == child_path.as_deref()
                        {
                            messages.clear();
                            first_prompt = None;
                            child_path = None;
                        }
                        messages.push(MessageIR {
                            role: RoleIR::Tool,
                            content: vec![ContentBlockIR::Unknown {
                                raw: payload.clone(),
                            }],
                            timestamp,
                        });
                    }
                    "message" => {
                        let role_str = payload.get("role").and_then(|r| r.as_str()).unwrap_or("");
                        let role = match role_str {
                            "user" => RoleIR::User,
                            "assistant" => RoleIR::Assistant,
                            "developer" | "system" => RoleIR::System,
                            _ => continue,
                        };

                        if role == RoleIR::System {
                            continue;
                        }

                        let blocks = parse_codex_content(&payload["content"]);
                        if !blocks.is_empty() {
                            if role == RoleIR::User {
                                let all_system = blocks.iter().all(|b| match b {
                                    ContentBlockIR::Text { text: t } => {
                                        let trimmed = t.trim();
                                        trimmed.starts_with('<')
                                            || trimmed.starts_with("# AGENTS.md")
                                            || trimmed.starts_with("# ")
                                                && trimmed.contains("instructions")
                                    }
                                    _ => false,
                                });
                                // Skip before capturing first_prompt so
                                // injected context never becomes the prompt.
                                if all_system {
                                    continue;
                                }
                                if first_prompt.is_none()
                                    && let Some(ContentBlockIR::Text { text: t }) = blocks.first()
                                    && !t.starts_with('<')
                                {
                                    first_prompt = Some(t.chars().take(100).collect());
                                }
                            }
                            messages.push(MessageIR {
                                role,
                                content: blocks,
                                timestamp,
                            });
                        }
                    }
                    "function_call" | "custom_tool_call" => {
                        let name = payload
                            .get("name")
                            .and_then(|n| n.as_str())
                            .unwrap_or("unknown")
                            .to_string();
                        let args = payload
                            .get("arguments")
                            .or_else(|| payload.get("input"))
                            .and_then(|a| a.as_str())
                            .unwrap_or("")
                            .to_string();
                        messages.push(MessageIR {
                            role: RoleIR::Assistant,
                            content: vec![ContentBlockIR::ToolUse {
                                name,
                                input: args,
                                id: payload["call_id"].as_str().map(str::to_owned),
                            }],
                            timestamp,
                        });
                    }
                    "function_call_output" | "custom_tool_call_output" => {
                        let output = payload
                            .get("output")
                            .and_then(|o| o.as_str())
                            .unwrap_or("")
                            .to_string();
                        messages.push(MessageIR {
                            role: RoleIR::Tool,
                            content: vec![ContentBlockIR::ToolResult {
                                content: output,
                                tool_use_id: payload["call_id"].as_str().map(str::to_owned),
                                is_error: false,
                            }],
                            timestamp,
                        });
                    }
                    _ => {}
                }
            }
            "event_msg" => {
                let payload = &v["payload"];
                let evt_type = payload.get("type").and_then(|t| t.as_str()).unwrap_or("");
                if evt_type == "user_message"
                    && let Some(msg) = payload.get("message").and_then(|m| m.as_str())
                    && first_prompt.is_none()
                    && !msg.is_empty()
                {
                    first_prompt = Some(msg.chars().take(100).collect());
                }
            }
            _ => {}
        }
    }

    let mut session = SessionIR {
        lineage: Default::default(),
        delegations: Vec::new(),
        id: session_id,
        tool_slug: "codex".to_string(),
        cwd,
        started_at,
        ended_at: None,
        first_prompt,
        summary: None,
        project: None,
        branch: None,
        messages,
        files_touched: Vec::new(),
        tools_used: Vec::new(),
        model: None,
        extensions: Default::default(),
    };
    session.tools_used = session.compute_tools_used();
    Ok(session)
}

fn parse_codex_content(val: &serde_json::Value) -> Vec<ContentBlockIR> {
    let arr = match val.as_array() {
        Some(a) => a,
        None => return vec![],
    };

    let mut blocks = Vec::new();
    for item in arr {
        let block_type = item.get("type").and_then(|t| t.as_str()).unwrap_or("");
        match block_type {
            "input_text" | "output_text" | "text" => {
                if let Some(text) = item.get("text").and_then(|t| t.as_str())
                    && !text.is_empty()
                {
                    blocks.push(ContentBlockIR::Text {
                        text: text.to_string(),
                    });
                }
            }
            _ => {}
        }
    }
    blocks
}

fn quick_parse_meta(path: &Path) -> Result<SessionMetaIR> {
    let mut session_id = extract_session_id_from_filename(path);
    let mut lineage = Lineage::default();
    // Session files can be tens of MB; only the first lines are needed.
    let reader = std::io::BufReader::new(crate::session::archive::reader(path)?);
    let mut cwd = None;
    let mut started_at = None;
    let mut first_prompt = None;

    let mut own_meta = false;
    for line in reader.lines().take(20).map_while(|l| l.ok()) {
        let v: serde_json::Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let entry_type = v.get("type").and_then(|t| t.as_str()).unwrap_or("");

        if entry_type == "session_meta" && !own_meta {
            own_meta = true;
            lineage = Lineage::codex(&v["payload"]);
            if let Some(id) = v["payload"]["id"].as_str() {
                session_id = id.to_owned();
            }
            let payload = &v["payload"];
            if let Some(c) = payload.get("cwd").and_then(|c| c.as_str()) {
                cwd = Some(c.to_string());
            }
            if let Some(ts) = payload.get("timestamp").and_then(|t| t.as_str()) {
                started_at = ts.parse::<DateTime<Utc>>().ok();
            }
        }

        if entry_type == "event_msg" && !lineage.is_child() {
            let payload = &v["payload"];
            let evt_type = payload.get("type").and_then(|t| t.as_str()).unwrap_or("");
            if evt_type == "user_message"
                && let Some(msg) = payload.get("message").and_then(|m| m.as_str())
                && first_prompt.is_none()
                && !msg.is_empty()
            {
                first_prompt = Some(msg.chars().take(100).collect());
            }
        }

        if cwd.is_some() && started_at.is_some() && first_prompt.is_some() {
            break;
        }
    }

    Ok(SessionMetaIR {
        lineage,
        id: session_id,
        tool_slug: "codex".to_string(),
        cwd,
        started_at,
        first_prompt,
        summary: None,
        project: None,
        source_path: Some(path.to_path_buf()),
    })
}

impl SessionAdapter for CodexSessionAdapter {
    fn tool_slug(&self) -> &str {
        "codex"
    }

    fn tool_name(&self) -> &str {
        "Codex CLI"
    }

    fn session_roots(&self) -> Vec<PathBuf> {
        dirs::home_dir()
            .map(|h| {
                vec![
                    h.join(".codex/sessions"),
                    h.join(".codex/archived_sessions"),
                ]
            })
            .unwrap_or_default()
    }

    fn list_sessions(&self) -> Result<Vec<SessionMetaIR>> {
        let dir = sessions_dir()?;
        let files = find_all_session_files(&dir)?;
        let mut sessions = Vec::new();
        for path in files {
            if let Ok(meta) = quick_parse_meta(&path) {
                sessions.push(meta);
            }
        }
        crate::session::lineage::link(&mut sessions);
        sessions.sort_by_key(|b| std::cmp::Reverse(b.started_at));
        Ok(sessions)
    }

    fn load_session(&self, id: &str) -> Result<SessionIR> {
        let meta = self
            .list_sessions()?
            .into_iter()
            .find(|m| m.id == id)
            .ok_or_else(|| AppError::SessionNotFound(id.to_owned()))?;
        self.load_from_meta(&meta)
    }

    fn load_from_meta(&self, meta: &SessionMetaIR) -> Result<SessionIR> {
        match &meta.source_path {
            Some(path) => Ok(parse_session_file(path)?.with_lineage(meta)),
            None => self.load_session(&meta.id),
        }
    }
}
