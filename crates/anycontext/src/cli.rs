use clap::{Parser, Subcommand};

#[derive(Clone, Copy, Debug, PartialEq, clap::ValueEnum)]
pub enum OutputFormat {
    Human,
    Json,
}

#[derive(Clone, Copy, Debug, PartialEq, clap::ValueEnum)]
pub enum FleetBackend {
    Auto,
    Store,
    Tmux,
}

#[derive(Clone, Copy, Debug, PartialEq, clap::ValueEnum)]
pub enum SessionContextMode {
    Brief,
    Full,
}

const LONG_ABOUT: &str = "\
anycontext keeps one canonical copy of your agent resources in ~/.agents/ and
mirrors them into every AI coding tool on the machine. Define a skill, sub-agent,
MCP server, hook, or permission rule once; Claude Code, Codex, GitHub Copilot,
Gemini CLI, Cursor, Cline, Windsurf, Amp, OpenCode, OpenHands, and Kimi CLI all
see it.

Three ideas cover the whole tool:

  store      ~/.agents/ holds the canonical copy of every managed resource.
  link       tools get a real copy of the store version (--symlink for symlinks).
  adopt      resources found on disk are pulled into the store, originals intact.
  profile    a named group of skills and agents. Turn it off and tools stop
             loading it; the store keeps it and turning it on brings it back.

Start with `anycontext bootstrap` so the agents on this machine learn to drive
anycontext themselves, then `anycontext sync --adopt` to bring existing resources
under management. Run bare `anycontext` for the interactive TUI.";

const AFTER_HELP: &str = "\
Examples:
  anycontext bootstrap                      install anycontext's own usage skills into every tool
  anycontext sync --adopt                   discover, adopt, link, and verify everything
  anycontext status                         what is managed and what is not
  anycontext manage add owner/repo --all-tools
  anycontext profile create web style-brand hallmark   group skills, then `profile off web`
  anycontext mcp add sr --command sr --args \"mcp serve\"
  anycontext mcp doctor                     every MCP-capable tool, its config path and dialect
  anycontext session search \"rate limit\" --role user --since 7d
  anycontext commands --format json         the full command tree, machine-readable

Every command accepts the global --format json flag for machine-readable output.";

#[derive(Parser)]
#[command(
    name = "anycontext",
    version,
    about = "Universal agent skill, sub-agent, and MCP manager across AI coding tools",
    long_about = LONG_ABOUT,
    after_help = AFTER_HELP,
    after_long_help = AFTER_HELP,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Output format
    #[arg(long, global = true, value_enum, default_value = "human")]
    pub format: OutputFormat,
}

#[derive(Subcommand)]
pub enum Command {
    /// Manage resources (skills, agents, memories)
    Manage {
        #[command(subcommand)]
        action: ManageAction,
    },
    /// Show managed and unmanaged resource inventory
    Status {
        /// Root directory for broad discovery (default: $HOME)
        #[arg(long)]
        root: Option<String>,
        /// Skip broad discovery, only scan known tool dirs
        #[arg(long)]
        fast: bool,
        /// Extra paths to scan (bypasses SKIP_DIRS)
        #[arg(long, value_delimiter = ',')]
        path: Option<Vec<String>>,
    },
    /// Discover, adopt, link, and verify all resources
    Sync {
        /// Root directory for broad discovery (default: $HOME)
        #[arg(long)]
        root: Option<String>,
        /// Skip broad scan, only check known dirs
        #[arg(long)]
        fast: bool,
        /// Auto-adopt all discovered resources without prompting
        #[arg(long)]
        adopt: bool,
        /// Extra paths to scan (bypasses SKIP_DIRS)
        #[arg(long, value_delimiter = ',')]
        path: Option<Vec<String>>,
    },
    /// Manage AI coding sessions
    Session {
        #[command(subcommand)]
        action: SessionAction,
    },
    /// Token, cost and effort splits, and how often each skill, subagent, MCP server and tool was called
    #[command(after_help = "\
Examples:
  anycontext usage                          last 30 days, every tool
  anycontext usage --since 7d --source claude
  anycontext usage --since all --top 0      all time, every row
  anycontext usage --project anycontext --format json

Cost is an estimate at API list prices. Claude and OpenAI prices are built in; add other
models to ~/.agents/pricing.yml (USD per million tokens, keyed by model prefix):

  gemini-3-flash:
    input: 0.5
    output: 3
    cache_read: 0.05")]
    Usage {
        /// Start of the window: YYYY-MM-DD, RFC 3339, a relative age (7d, 24h), or `all`
        #[arg(long, default_value = "30d")]
        since: String,
        /// End of the window (same formats); default now
        #[arg(long)]
        until: Option<String>,
        /// Only one tool's sessions: claude, codex, copilot, gemini
        #[arg(long)]
        source: Option<String>,
        /// Only sessions whose working directory contains this text
        #[arg(long)]
        project: Option<String>,
        /// Rows per table; 0 shows every row
        #[arg(long, default_value_t = 10)]
        top: usize,
    },
    /// Create, check and sync project guidance
    Project {
        #[command(subcommand)]
        action: ProjectAction,
    },
    /// Remove broken resources, stale symlinks, and orphaned entries
    Prune {
        /// Actually remove — default is dry-run (show only)
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Manage MCP servers across AI tools
    Mcp {
        #[command(subcommand)]
        action: McpAction,
    },
    /// Import and list planning artifacts (~/.agents/plans/)
    Plans {
        #[command(subcommand)]
        action: PlansAction,
    },
    /// Sync a portable permission profile into each tool's allowlist
    Permissions {
        #[command(subcommand)]
        action: PermissionsAction,
    },
    /// Inventory and export installed plugins
    Plugins {
        #[command(subcommand)]
        action: PluginsAction,
    },
    /// Group skills and agents into profiles and turn the groups on or off
    #[command(
        visible_alias = "profiles",
        long_about = "\
A tool lists every linked skill at the start of every session, so each one costs
context whether or not it is used. A profile groups skills and agents that belong
to one kind of work. Turn the profile off and their links leave every tool
directory. The store keeps the resources, and turning the profile on restores
exactly the links that were there.

A resource in no profile is always linked. A resource in several profiles stays
linked while any one of them is on.

Definitions live in ~/.agents/profiles.yml and travel with the store. A profile
with `enabled: false` there starts off on every machine. `profile on` and
`profile off` record this machine's own choice, which wins over that default.
`sync` applies the current state, so an edited file takes effect on the next sync."
    )]
    Profile {
        #[command(subcommand)]
        action: ProfileAction,
    },
    /// Manage portable lifecycle hooks (~/.agents/hooks/)
    Hooks {
        #[command(subcommand)]
        action: HooksAction,
    },
    /// Manage multi-agent fleets
    Fleet {
        /// Fleet backend (auto prefers tmux when available, otherwise store)
        #[arg(long, value_enum, default_value = "auto")]
        backend: FleetBackend,
        #[command(subcommand)]
        action: FleetAction,
    },
    /// Manage git worktrees under <repo>/.worktrees/
    Worktree {
        #[command(subcommand)]
        action: WorktreeAction,
    },
    /// Install anycontext's own usage skills so AI tools know how to drive it
    #[command(long_about = "\
Write the skills bundled in this binary (anycontext, resource-conventions)
into ~/.agents/skills/ and link them into every installed AI tool, so the agents
on this machine can discover and drive anycontext without being told how.

Idempotent: re-running refreshes bundled content anycontext owns. A same-named
skill you brought yourself is kept untouched unless you pass --force.")]
    Bootstrap {
        /// Link into specific tools (comma-separated slugs) instead of all
        #[arg(long, value_delimiter = ',')]
        tools: Option<Vec<String>>,
        /// Replace a same-named skill that anycontext does not own, and relink everywhere
        #[arg(long)]
        force: bool,
        /// Symlink into tool dirs instead of copying (default is copy)
        #[arg(long)]
        symlink: bool,
    },
    /// List every supported AI tool, whether it is installed, and where it stores things
    Tools,
    /// Print the full command tree (use --format json for machine-readable output)
    Commands,
    /// Update anycontext to the latest release
    Update,
    /// Print version
    Version,
}

#[derive(Subcommand)]
pub enum ManageAction {
    /// Add a resource (local path, git URL, owner/repo, or discovered name)
    Add {
        /// Source: local path, git URL, owner/repo, or name of a discovered resource
        source: String,
        /// Override auto-detected kind
        #[arg(long, value_parser = ["skill", "agent", "project-config", "instruction-file", "llms-txt", "memory", "session", "plan"])]
        kind: Option<String>,
        /// Link to specific tools (comma-separated slugs)
        #[arg(long, value_delimiter = ',')]
        tools: Option<Vec<String>>,
        /// Link to all detected tools
        #[arg(long)]
        all_tools: bool,
        /// Symlink into tool dirs instead of copying (default is copy)
        #[arg(long)]
        symlink: bool,
    },
    /// Remove a managed resource
    Remove {
        /// Resource name
        name: String,
    },
    /// Copy a skill or agent into a project (from the store or another project)
    #[command(long_about = "\
Copy a skill or agent into a project's own tool directories, for example
<project>/.claude/skills/<name>. SOURCE is the name of a managed resource in the
global store, or a path to a skill directory or agent .md file in another
project. Nothing is overwritten and originals at a path are never deleted.

With --from <tool>, SOURCE is a name in that tool's directory of the project
(--from-project, default --to), so the same project can move a skill from one
tool to another: `manage transfer deploy --to . --from claude-code --tools codex`.

Use --move to remove the source afterwards: a managed resource leaves the global
store (demotion), a --from source leaves that tool's directory. To promote a
project resource to every project, use `manage add <path>` instead.")]
    Transfer {
        /// Managed resource name, or a path to a skill dir or agent .md file
        source: String,
        /// Target project directory
        #[arg(long)]
        to: std::path::PathBuf,
        /// Tools to copy into (comma-separated slugs)
        #[arg(long, value_delimiter = ',', default_value = "claude-code")]
        tools: Vec<String>,
        /// Read SOURCE as a name in this tool's project directory (tool slug)
        #[arg(long)]
        from: Option<String>,
        /// Project holding the --from source (default: --to)
        #[arg(long, requires = "from")]
        from_project: Option<std::path::PathBuf>,
        /// Remove the source after copying (managed or --from sources only)
        #[arg(long = "move")]
        move_source: bool,
    },
    /// Manage all discovered resources at once
    All {
        /// Link to all detected tools
        #[arg(long)]
        all_tools: bool,
        /// Symlink into tool dirs instead of copying (default is copy)
        #[arg(long)]
        symlink: bool,
    },
    /// List managed resources
    List {
        /// Show duplicate resources
        #[arg(long)]
        dedup: bool,
        /// Only show content duplicates (same hash)
        #[arg(long)]
        by_hash: bool,
        /// Only show name duplicates (same name in multiple locations)
        #[arg(long)]
        by_name: bool,
    },
    /// Link a resource to a tool
    Link {
        /// Resource name
        name: String,
        /// Tool slug
        tool: String,
        /// Symlink into the tool dir instead of copying (default is copy)
        #[arg(long)]
        symlink: bool,
    },
    /// Unlink a resource from a tool
    Unlink {
        /// Resource name
        name: String,
        /// Tool slug
        tool: String,
    },
    /// Validate a SKILL.md or AGENT.md file
    Validate {
        /// Path to resource directory or markdown file (default: current dir)
        path: Option<String>,
    },
    /// Create a new resource from template
    Create {
        /// Resource name
        name: Option<String>,
        /// Resource kind
        #[arg(long, value_parser = ["skill", "agent", "project-config", "instruction-file", "llms-txt", "memory", "session", "plan"])]
        kind: Option<String>,
    },
    /// Update managed resources
    Update {
        /// Resource name (all if omitted)
        name: Option<String>,
    },
    /// Verify integrity of managed resources (checksum validation)
    #[command(long_about = "\
Report resources that need a person: a store resource that is missing, a git or
local resource whose store copy was changed, or a tool copy that was edited in
place. Ordinary change is not an issue. `sync` follows edits to observed files
(project configs, llms.txt, memories), accepts store updates to resources with
no upstream, and rewrites tool copies that are merely behind the store.

--repair rewrites edited tool copies from the store. Each replaced copy is kept
first under <config dir>/backups/<timestamp>/<tool>/.")]
    Verify {
        /// Accept the current store state and update recorded hashes
        #[arg(long, conflicts_with = "repair")]
        accept: bool,
        /// Rewrite tool copies that were edited in place from the store (the
        /// replaced copies are backed up first)
        #[arg(long)]
        repair: bool,
        /// Limit --accept or --repair to this resource
        #[arg(long)]
        name: Option<String>,
    },
    /// List or sync memories across Claude Code projects
    Memory {
        /// Filter by project name or path
        #[arg(long)]
        project: Option<String>,
        /// Filter by memory type (user, feedback, project, reference)
        #[arg(long = "type")]
        mem_type: Option<String>,
        /// Pull tool memories into the canonical store (~/.agents/memories/)
        #[arg(long, conflicts_with = "push")]
        pull: bool,
        /// Push canonical memories back into tool stores
        #[arg(long)]
        push: bool,
    },
}

#[derive(Subcommand)]
pub enum ProjectAction {
    /// Draft missing project guides without replacing existing files
    Init {
        /// Project root
        #[arg(default_value = ".")]
        path: std::path::PathBuf,
        /// Preview the complete drafts without writing files
        #[arg(long)]
        dry_run: bool,
        /// Find local user messages about this topic. Report references only
        #[arg(long, value_name = "TOPIC")]
        sessions: Option<String>,
    },
    /// Check for missing guides, unfinished drafts and broken local links
    Check {
        /// Project root
        #[arg(default_value = ".")]
        path: std::path::PathBuf,
    },
    /// Sync a project's instruction files into ~/.agents/projects/
    Sync {
        /// Project name or path (syncs all if omitted)
        project: Option<String>,
    },
    /// Stop auto-sync for a project (copy stays but goes stale)
    Desync {
        /// Project name, path, or store key
        project: String,
    },
    /// Remove a project's synced copy from ~/.agents/ (originals untouched)
    Remove {
        /// Project name, path, or store key
        project: String,
    },
    /// Show synced/desynced/discovered project status
    Status {
        /// Show detailed status for a specific project (name, path, or store key)
        #[arg(long)]
        project: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum McpAction {
    /// Register an MCP server in the canonical store and AI tool configs
    Add {
        /// Server name (e.g. "sr")
        name: String,
        /// Command to run a stdio server (e.g. "sr")
        #[arg(long)]
        command: Option<String>,
        /// Arguments for the command (e.g. "mcp serve")
        #[arg(long, value_delimiter = ' ')]
        args: Vec<String>,
        /// Environment variables as KEY=VALUE (repeatable)
        #[arg(long = "env", value_name = "KEY=VAL")]
        env: Vec<String>,
        /// URL for an http/sse server
        #[arg(long)]
        url: Option<String>,
        /// Transport type: stdio, http, or sse
        #[arg(long = "type", value_parser = ["stdio", "http", "sse"])]
        server_type: Option<String>,
        /// Register only in a specific tool (claude-code, gemini-cli, cursor)
        #[arg(long)]
        tool: Option<String>,
    },
    /// Remove an MCP server everywhere (canonical store and all tool configs)
    Remove {
        /// Server name
        name: String,
    },
    /// List MCP servers (canonical store + per-tool registrations)
    List,
    /// Inject a stored server into tool config(s)
    Link {
        /// Name of a server in the canonical store
        name: String,
        /// Target a specific tool
        #[arg(long)]
        tool: Option<String>,
        /// Link to all installed MCP-capable tools
        #[arg(long)]
        all_tools: bool,
    },
    /// Remove a server from tool config(s), keeping the canonical store
    Unlink {
        /// Server name
        name: String,
        /// Unlink only from a specific tool (claude-code, gemini-cli, cursor)
        #[arg(long)]
        tool: Option<String>,
    },
    /// Link all canonical servers to all installed MCP-capable tools
    Sync,
    /// Pull servers registered directly in tool configs into the canonical store
    #[command(long_about = "\
Read every installed tool's native MCP config and copy any server anycontext does
not already know about into ~/.agents/mcp/. Non-destructive in both directions:
tool configs are never modified, and a name already in the store keeps its
stored definition.

With --project, promote servers from that project's .mcp.json instead: they are
copied into the canonical store and linked into every MCP-capable tool, so they
become available in all projects. `sync` never does this on its own.")]
    Adopt {
        /// Promote servers from this project's .mcp.json instead of tool configs
        #[arg(long)]
        project: Option<std::path::PathBuf>,
        /// Only these servers (repeatable; default: all in the file)
        #[arg(long = "name")]
        names: Vec<String>,
    },
    /// Show every MCP-capable tool, its config path, dialect, and server count
    Doctor,
}

#[derive(Subcommand)]
pub enum ProfileAction {
    /// List profiles with their state and member counts
    List,
    /// Show one profile: members, where each is linked, shared membership
    Show {
        /// Profile name
        name: String,
    },
    /// Create a profile from managed skills and agents
    Create {
        /// Profile name (lowercase letters, digits, '-' and '_')
        name: String,
        /// Skills or agents to put in it (skill:<name> or agent:<name> when a name is both)
        members: Vec<String>,
        /// What this group is for
        #[arg(long)]
        description: Option<String>,
        /// Start turned off on every machine (writes `enabled: false`)
        #[arg(long)]
        off: bool,
    },
    /// Add skills or agents to a profile
    Add {
        /// Profile name
        name: String,
        /// Skills or agents to add
        #[arg(required = true)]
        members: Vec<String>,
    },
    /// Take skills or agents out of a profile
    #[command(visible_alias = "rm")]
    Remove {
        /// Profile name
        name: String,
        /// Skills or agents to take out
        #[arg(required = true)]
        members: Vec<String>,
    },
    /// Delete a profile. Its resources become always linked again
    Delete {
        /// Profile name
        name: String,
    },
    /// Turn profiles on for this machine and restore their links
    #[command(visible_alias = "enable")]
    On {
        /// Profile names
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// Turn profiles off for this machine and remove their links from every tool
    #[command(visible_alias = "disable")]
    Off {
        /// Profile names
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// Make tool directories match the current profile state
    Apply,
}

#[derive(Subcommand)]
pub enum HooksAction {
    /// Add a hook script into the canonical store
    Add {
        /// Path to the hook script
        path: String,
    },
    /// List hooks (canonical store + per-tool)
    List,
    /// Link a stored hook into tool hook directories
    Link {
        /// Hook name (filename in the store)
        name: String,
        /// Target a specific tool (claude-code)
        #[arg(long)]
        tool: Option<String>,
        /// Link to all hooks-capable tools
        #[arg(long)]
        all_tools: bool,
    },
}

#[derive(Subcommand)]
pub enum FleetAction {
    /// Check selected backend, agent CLIs, anycontext, and notifier availability
    Doctor,
    /// Survey active backend state before adopting or spawning agents
    Survey {
        /// Optional backend session or fleet to inspect
        session: Option<String>,
    },
    /// Create or adopt a fleet
    Start {
        /// Fleet/session name
        fleet: String,
    },
    /// Tag an existing pane as a fleet agent
    Adopt {
        /// Fleet/session name
        fleet: String,
        /// Fleet pane id, such as %7 or store:fleet:agent-1
        pane: String,
        /// Agent display name
        #[arg(long)]
        name: Option<String>,
        /// Agent tool name
        #[arg(long)]
        tool: Option<String>,
    },
    /// Add a workstream window to a fleet
    Group {
        /// Fleet/session name
        fleet: String,
        /// Window name
        name: String,
    },
    /// Launch an agent CLI in a fleet window
    Spawn {
        /// Fleet/session name
        fleet: String,
        /// Window id or name
        window: String,
        /// Tool to launch: auto, claude, codex, copilot, or agy
        tool: String,
        /// Agent display name
        #[arg(long)]
        name: Option<String>,
        /// Working directory for the agent CLI
        #[arg(long, conflicts_with = "worktree")]
        dir: Option<String>,
        /// Create or reuse <repo>/.worktrees/<name> and launch the agent there
        #[arg(long)]
        worktree: Option<String>,
        /// Repository path for --worktree (default: current directory)
        #[arg(long)]
        repo: Option<String>,
        /// Branch to create for --worktree (default: worktree-<name>)
        #[arg(long)]
        branch: Option<String>,
        /// Base ref for --worktree (default: origin/HEAD when set, otherwise HEAD)
        #[arg(long)]
        base: Option<String>,
    },
    /// Send a message to a fleet pane
    Send {
        /// Fleet pane id
        pane: String,
        /// Message text
        #[arg(required = true, trailing_var_arg = true)]
        text: Vec<String>,
    },
    /// Capture recent output from a pane
    Capture {
        /// Fleet pane id
        pane: String,
        /// Number of lines to capture
        lines: Option<usize>,
    },
    /// List agents in a fleet with inferred state
    List {
        /// Fleet/session name
        fleet: String,
    },
    /// Classify one fleet pane
    State {
        /// Fleet/session name
        fleet: String,
        /// Fleet pane id
        pane: String,
    },
    /// Record a fleet agent state transition
    Mark {
        /// Fleet/session name
        fleet: String,
        /// Fleet pane id
        pane: String,
        /// New agent state
        #[arg(value_parser = ["running", "idle", "needs-permission", "error", "stuck", "done", "relayed"])]
        state: String,
        /// Optional note to record with the transition
        #[arg(long)]
        note: Option<String>,
    },
    /// Ingest a guardian state-transition contract line
    Event {
        /// Fleet/session name
        fleet: String,
        /// Guardian line: GUARDIAN[<pane>]: <state> - <summary> - <action>
        #[arg(required = true, trailing_var_arg = true)]
        line: Vec<String>,
    },
    /// Alert the user about a fleet event
    Ping {
        /// Fleet/session name
        fleet: String,
        /// Message text
        message: String,
        /// Optional pane id to target
        pane: Option<String>,
    },
    /// Start or report the fleet dashboard
    Dashboard {
        /// Fleet/session name
        fleet: String,
    },
    /// Print the backend attach or inspection command for a fleet
    Attach {
        /// Fleet/session name
        fleet: String,
    },
    /// Tear down a fleet in the selected backend
    Kill {
        /// Fleet/session name
        fleet: String,
    },
}

#[derive(Subcommand)]
pub enum WorktreeAction {
    /// List git worktrees for a repository
    List {
        /// Repository path (default: current directory)
        repo: Option<String>,
    },
    /// Create a worktree under <repo>/.worktrees/<name>
    Create {
        /// Worktree slug and default branch suffix
        name: String,
        /// Repository path (default: current directory)
        #[arg(long)]
        repo: Option<String>,
        /// Branch to create (default: worktree-<name>)
        #[arg(long)]
        branch: Option<String>,
        /// Base ref (default: origin/HEAD when set, otherwise HEAD)
        #[arg(long)]
        base: Option<String>,
    },
    /// Remove a worktree under <repo>/.worktrees/
    Remove {
        /// Worktree name or path
        target: String,
        /// Repository path (default: current directory)
        #[arg(long)]
        repo: Option<String>,
        /// Pass --force to git worktree remove
        #[arg(long)]
        force: bool,
        /// Delete the checked-out branch after removing the worktree
        #[arg(long)]
        delete_branch: bool,
    },
}

#[derive(Subcommand)]
pub enum PluginsAction {
    /// List installed plugins (Claude Code)
    List,
    /// Export a portable plugin manifest (~/.agents/plugins.yml or a path)
    Export {
        /// Write to a specific file instead of the default manifest
        #[arg(short, long)]
        output: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum PermissionsAction {
    /// Scaffold ~/.agents/permissions.yml with example rules
    Init {
        /// Overwrite an existing profile
        #[arg(long)]
        force: bool,
    },
    /// Translate the profile into each tool's native allowlist
    Sync {
        /// Sync only a specific tool (claude-code, gemini-cli)
        #[arg(long)]
        tool: Option<String>,
        /// Show what would change without writing
        #[arg(long)]
        dry_run: bool,
    },
    /// Show the profile and per-tool rendered allowlists
    Show {
        /// Show only a specific tool
        #[arg(long)]
        tool: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum PlansAction {
    /// Import planning artifacts into the canonical store (~/.agents/plans/)
    Import {
        /// Source to import from (currently: gemini)
        #[arg(default_value = "gemini")]
        source: String,
    },
    /// List plans in the canonical store
    List,
}

#[derive(Subcommand)]
pub enum SessionAction {
    /// Store compressed originals and normalized JSON locally for one or all tools
    Archive { source: Option<String> },
    /// Show the policy for routing or syncing context between sessions and fleet panes
    Policy,
    /// List recent sessions, newest first, across one source or all of them
    List {
        /// Source to list (claude, codex, copilot, gemini); omit for every source
        source: Option<String>,
        /// Only sessions whose project or cwd contains this text
        #[arg(long)]
        project: Option<String>,
        /// Only sessions started at or after this time (YYYY-MM-DD, RFC 3339, or 7d/24h)
        #[arg(long)]
        since: Option<String>,
        /// Only sessions started at or before this time
        #[arg(long)]
        until: Option<String>,
        /// Maximum sessions to return
        #[arg(long, default_value = "20")]
        limit: usize,
    },
    /// Search session transcripts by text, role, project, files, or date
    #[command(long_about = "\
Search every AI coding session on the machine — Claude Code, Codex, GitHub
Copilot, Gemini CLI — and report which ones match and where.

Metadata filters (--source, --project, --since, --until) are applied before any
transcript is opened, so narrowing by date or project is cheap. Text, role,
file, and tool filters then scan the surviving transcripts message by message.

--role user is the flag for \"find what I actually asked\", as opposed to the
assistant restating it. Each JSON result carries an export_command that prints
the full session.

Examples:
  anycontext session search \"rate limit\" --role user
  anycontext session search --source copilot --project anycontext --since 7d --format json
  anycontext session search \"cargo\\s+build\" --regex --hits 10 --context 400
  anycontext session search --tool-used Bash --limit 50")]
    Search {
        /// Search local JSON snapshots instead of live vendor files
        #[arg(long)]
        archived: bool,
        /// Text to look for; omit to list sessions matching the metadata filters
        query: Option<String>,
        /// Narrow which messages the query may match (user, assistant, system, tool)
        #[arg(long = "role", value_delimiter = ',', requires = "query")]
        roles: Vec<String>,
        /// Restrict to these sources (claude, codex, copilot, gemini)
        #[arg(long = "source", value_delimiter = ',')]
        sources: Vec<String>,
        /// Only sessions whose project or cwd contains this text
        #[arg(long)]
        project: Option<String>,
        /// Only sessions that touched a file path containing this text
        #[arg(long)]
        file: Option<String>,
        /// Only sessions that called this tool
        #[arg(long = "tool-used")]
        tool_used: Option<String>,
        /// Only sessions started at or after this time (YYYY-MM-DD, RFC 3339, or 7d/24h)
        #[arg(long)]
        since: Option<String>,
        /// Only sessions started at or before this time
        #[arg(long)]
        until: Option<String>,
        /// Maximum sessions to return
        #[arg(long, default_value = "20")]
        limit: usize,
        /// Maximum matches reported per session
        #[arg(long, default_value = "3")]
        hits: usize,
        /// Excerpt width in characters around each match
        #[arg(long, default_value = "160")]
        context: usize,
        /// Treat the query as a regular expression
        #[arg(long)]
        regex: bool,
        /// Match case exactly
        #[arg(long)]
        case_sensitive: bool,
        /// Return whole matched messages instead of excerpts
        #[arg(long)]
        full: bool,
        /// Ceiling on how many transcripts are opened
        #[arg(long, default_value = "500")]
        scan: usize,
    },
    /// Fuzzy-find a session across all sources
    Find,
    /// Correlate active fleet panes with known session transcripts
    Active {
        /// Show only one fleet pane
        #[arg(long)]
        pane: Option<String>,
    },
    /// Export a session as markdown
    Export {
        /// Read a snapshot key returned by search --archived
        #[arg(long, requires = "id", conflicts_with = "last")]
        archived: bool,
        /// Source (claude, codex, copilot, gemini)
        source: String,
        /// Session ID (omit if using --last)
        id: Option<String>,
        /// Use the most recent session
        #[arg(long)]
        last: bool,
        /// Write to file instead of stdout
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Translate a session from one tool into a portable handoff staged for another
    Sync {
        /// Source tool (claude, codex, copilot, gemini)
        source: String,
        /// Target tool the handoff is staged for
        target: String,
        /// Session ID (omit if using --last)
        id: Option<String>,
        /// Use the most recent source session
        #[arg(long)]
        last: bool,
        /// Context policy: brief excludes system/developer/tool output; full stages rendered transcript
        #[arg(long, value_enum, default_value = "brief")]
        context: SessionContextMode,
        /// Add an operator note to the staged handoff
        #[arg(long)]
        note: Option<String>,
    },
    /// Render a JSON session or stage existing Markdown for a target tool
    Import {
        /// Target tool (claude, codex, copilot, gemini)
        target: String,
        /// SessionIR JSON (.json or .json.zst) or existing Markdown
        file: String,
        /// Context to render from JSON
        #[arg(long, value_enum, default_value = "brief")]
        context: SessionContextMode,
    },
    /// Route allowed session context into a fleet pane
    Route {
        /// Source tool (claude, codex, copilot, gemini)
        source: String,
        /// Target fleet pane id
        pane: String,
        /// Session ID (omit if using --last)
        id: Option<String>,
        /// Use the most recent source session
        #[arg(long)]
        last: bool,
        /// Fleet backend used to deliver the context
        #[arg(long, value_enum, default_value = "auto")]
        backend: FleetBackend,
        /// Context policy: brief excludes system/developer/tool output; full sends rendered transcript
        #[arg(long, value_enum, default_value = "brief")]
        context: SessionContextMode,
        /// Add an operator note to the routed context
        #[arg(long)]
        note: Option<String>,
        /// Render the routed context without sending it to the fleet pane
        #[arg(long)]
        dry_run: bool,
    },
    /// Route the best-matched active session context into a fleet pane
    RouteActive {
        /// Target fleet pane id
        pane: String,
        /// Fleet backend used to deliver the context
        #[arg(long, value_enum, default_value = "auto")]
        backend: FleetBackend,
        /// Context policy: brief excludes system/developer/tool output; full sends rendered transcript
        #[arg(long, value_enum, default_value = "brief")]
        context: SessionContextMode,
        /// Add an operator note to the routed context
        #[arg(long)]
        note: Option<String>,
        /// Render the routed context without sending it to the fleet pane
        #[arg(long)]
        dry_run: bool,
    },
    /// Route matched active session context into every matched pane in a fleet
    RouteFleet {
        /// Fleet/session name
        fleet: String,
        /// Override delivery backend for all panes; auto uses each matched pane backend
        #[arg(long, value_enum, default_value = "auto")]
        backend: FleetBackend,
        /// Context policy: brief excludes system/developer/tool output; full sends rendered transcript
        #[arg(long, value_enum, default_value = "brief")]
        context: SessionContextMode,
        /// Add an operator note to each routed context
        #[arg(long)]
        note: Option<String>,
        /// Render route previews without sending them to fleet panes
        #[arg(long)]
        dry_run: bool,
    },
}
