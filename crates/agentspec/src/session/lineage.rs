//! Vendor evidence only. A fork, shared cwd or matching timestamp never establishes parentage.
use super::ir::*;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lineage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_call_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Child>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Child {
    pub id: String,
    pub call_id: Option<String>,
    pub agent_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Delegation {
    pub tool: String,
    pub call_id: Option<String>,
    pub child: Option<String>,
    pub target: Option<String>,
    pub timestamp: Option<DateTime<Utc>>,
    pub result_at: Option<DateTime<Utc>>,
    pub is_error: bool,
}

impl Lineage {
    pub fn empty(&self) -> bool {
        self == &Self::default()
    }
    pub fn is_child(&self) -> bool {
        self.parent.is_some() || self.agent.is_some()
    }
    pub fn codex(p: &Value) -> Self {
        let sub = &p["source"]["subagent"];
        let spawn = &sub["thread_spawn"];
        let parent = p["parent_thread_id"]
            .as_str()
            .or_else(|| spawn["parent_thread_id"].as_str());
        let agent = sub
            .as_str()
            .or_else(|| sub["other"].as_str())
            .or_else(|| spawn["agent_role"].as_str())
            .or_else(|| (!sub.is_null()).then_some("subagent"));
        Self {
            parent: parent.map(str::to_owned),
            agent: agent.map(str::to_owned),
            agent_path: p["agent_path"]
                .as_str()
                .or_else(|| spawn["agent_path"].as_str())
                .map(str::to_owned),
            ..Default::default()
        }
    }
}

// Each adapter calls this on its own sessions, before filters or pagination.
pub fn link(rows: &mut [SessionMetaIR]) {
    let mut children: BTreeMap<String, BTreeMap<String, Child>> = BTreeMap::new();
    for row in rows.iter() {
        if let Some(parent) = &row.lineage.parent
            && parent != &row.id
        {
            children.entry(parent.clone()).or_default().insert(
                row.id.clone(),
                Child {
                    id: row.id.clone(),
                    call_id: row.lineage.parent_call_id.clone(),
                    agent_path: row.lineage.agent_path.clone(),
                },
            );
        }
    }
    for row in rows {
        if let Some(child) = children.get(&row.id) {
            row.lineage.children = child.values().cloned().collect();
        }
    }
}

impl SessionIR {
    pub fn with_lineage(mut self, meta: &SessionMetaIR) -> Self {
        self.lineage = meta.lineage.clone();
        let mut calls = HashMap::new();
        for msg in &self.messages {
            for block in &msg.content {
                match block {
                    ContentBlockIR::ToolUse { name, id, input }
                        if matches!(
                            name.as_str(),
                            "Agent"
                                | "Task"
                                | "spawn_agent"
                                | "collaboration.spawn_agent"
                                | "send_input"
                                | "send_message"
                                | "followup_task"
                                | "wait_agent"
                                | "close_agent"
                                | "resume_agent"
                                | "interrupt_agent"
                        ) =>
                    {
                        let args = serde_json::from_str::<Value>(input).unwrap_or_default();
                        let target = ["target", "agent_id", "id", "task_name", "subagent_type"]
                            .iter()
                            .find_map(|k| args[*k].as_str())
                            .map(str::to_owned);
                        let child = self
                            .lineage
                            .children
                            .iter()
                            .find(|c| id.is_some() && c.call_id == *id)
                            .map(|c| c.id.clone());
                        if let Some(key) = id {
                            calls.insert(key, self.delegations.len());
                        }
                        self.delegations.push(Delegation {
                            tool: name.clone(),
                            call_id: id.clone(),
                            child,
                            target,
                            timestamp: msg.timestamp,
                            result_at: None,
                            is_error: false,
                        });
                    }
                    ContentBlockIR::ToolResult {
                        tool_use_id: Some(id),
                        content,
                        is_error,
                    } => {
                        let Some(i) = calls.remove(id) else { continue };
                        let event = &mut self.delegations[i];
                        event.result_at = msg.timestamp;
                        event.is_error = *is_error;
                        if !*is_error
                            && matches!(
                                event.tool.as_str(),
                                "spawn_agent" | "collaboration.spawn_agent"
                            )
                        {
                            let result = serde_json::from_str::<Value>(content).unwrap_or_default();
                            if let Some(path) = result["task_name"].as_str() {
                                event.target = Some(path.into());
                                let mut matched = self
                                    .lineage
                                    .children
                                    .iter()
                                    .filter(|c| c.agent_path.as_deref() == Some(path));
                                if let Some(c) = matched.next()
                                    && matched.next().is_none()
                                {
                                    event.child = Some(c.id.clone());
                                }
                            }
                            if let Some(id) = result["agent_id"].as_str() {
                                event.child = Some(id.into());
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        self
    }
}
