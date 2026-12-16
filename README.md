<p align="center">
  <h1 align="center">anycontext</h1>
  <p align="center">
    Your context, any agent: skills, agents, MCP servers, memories and sessions in every AI coding tool.
    <br />
    <sub>Formerly <code>agentspec</code>.</sub>
    <br /><br />
    <a href="#installation">Install</a>
    &middot;
    <a href="https://github.com/urmzd/anycontext/issues">Report Bug</a>
    &middot;
    <a href="https://crates.io/crates/anycontext">Crates.io</a>
  </p>
</p>

<p align="center">
  <a href="https://github.com/urmzd/anycontext/actions/workflows/ci.yml"><img src="https://github.com/urmzd/anycontext/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/anycontext"><img src="https://img.shields.io/crates/v/anycontext.svg" alt="crates.io"></a>
  &nbsp;
  <a href="LICENSE"><img src="https://img.shields.io/github/license/urmzd/anycontext" alt="License"></a>
</p>

## Showcase

<table align="center">
  <tr>
    <td align="center">
      <img src="showcase/tui-demo.gif" alt="anycontext TUI demo" width="400" />
      <br />
      <sub><b>Interactive TUI: every tab, including MCP server management</b></sub>
    </td>
    <td align="center">
      <img src="showcase/tui.png" alt="anycontext TUI skills tab with per-tool link state" width="400" />
      <br />
      <sub><b>One skill, linked into every tool you choose</b></sub>
    </td>
  </tr>
</table>

## Contents

- [Features](#features)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Usage](#usage)
- [Configuration](#configuration)
- [Workspace crates](#workspace-crates)
- [Roadmap](#roadmap)
- [Agent Skill](#agent-skill)
- [License](#license)

## Features

- **Unified resource management.** Add, remove, link, validate, and create skills, agents, memories, project configs, instruction files, and llms-txt across tools.
- **Discovery & sync.** Discover and adopt resources, then refresh explicitly selected tool links.
- **Integrity verification.** Checksums tell ordinary change from real drift. `sync` follows edits to files you own and store updates, and refreshes tool copies that are only out of date. Only a missing resource, a changed git or local resource, or a tool copy edited in place is reported.
- **Profiles.** Group skills and agents by the kind of work they serve and turn a group off. Its links leave every tool, so the tool stops listing those skills in every session. The store keeps them, and turning the profile on restores the same links.
- **Usage.** `usage` reads every tool's transcripts and reports tokens and estimated cost split by tool, model, effort, project, and day, plus how often each skill, subagent, MCP server, tool, and slash command was called, next to the managed inventory and the skills no session used.
- **Sessions.** List, search, fuzzy-find, and export AI coding sessions (Claude, Codex, Copilot, Gemini) as markdown, plus cross-tool sync/import of portable handoffs. `session search` filters by text, role (`--role user` finds what you actually asked), project, files touched, tool used, and date, in human or JSON output. Copilot exports are enriched with summary, repo, branch, files touched, checkpoints, and references.
- **Fleets.** Manage multi-agent fleets through a backend interface: a no-tmux store backend for portable orchestration state, and a native tmux backend compatible with the `orchestrate-agents` fleet helper.
- **Worktrees.** Create, list, and remove per-repo git worktrees under `<repo>/.worktrees/` without switching the primary checkout.
- **MCP server management.** Register a server once and have it appear natively in all 9 MCP-capable tools, whatever dialect each speaks: `mcpServers` JSON (Claude Code, Gemini CLI, Cursor, GitHub Copilot, Windsurf, Cline), Amp's `amp.mcpServers` key, Codex's `[mcp_servers.<name>]` TOML tables, and OpenCode's `mcp` key. `mcp adopt` pulls tool-native servers into the canonical store; `mcp doctor` shows every target, path, and dialect.
- **Permission profile sync.** Maintain one portable allowlist and translate it into Claude and Gemini native permission settings.
- **Hook management.** Store lifecycle hook scripts once and link them into tool hook directories.
- **Plugin tracking.** Inventory installed Claude Code plugins and export a portable manifest.
- **Planning artifacts.** Import Gemini CLI antigravity plans into the canonical store and list them.
- **Memory browser.** Browse Claude Code memories across projects, filter by type, and pull/push between tools and the shared store.
- **Project sync.** Sync project-level instruction files (AGENTS.md, CLAUDE.md, llms.txt) into a shared store.
- **Bootstrap.** `anycontext bootstrap` installs anycontext's own usage skills into every detected tool, so the agents on the machine can discover and drive it without being told how.
- **Introspection.** `anycontext tools` reports every supported tool and where it stores things; `anycontext commands --format json` dumps the whole command tree for agents.
- **Prune.** Remove broken resources and stale symlinks in one pass.
- **Deduplication.** Find duplicate resources by content hash or name.
- **TUI.** Interactive terminal UI with tabbed views for skills, agents, tools, sessions, fleets, memories, and configs. The Fleets tab includes backend-selected agent creation with `a` including optional managed worktree creation, a scrollable selected-agent message panel for store-backed transcripts and tmux captures, direct message sending with `s`, guardian event ingestion with `e`, state marking with `m`, attach command preview with `t`, route policy review with `i`, brief/full context toggling with `c`, matched-session route preview/routing with `p`/`r`, and fleet-wide preview/routing with `P`/`R`. It inherits your terminal theme.
- **IR layer.** Canonical representation with vendor adapters (agentskills, Claude, Gemini) plus instruction-file adapters (AGENTS.md, CLAUDE.md, llms.txt). Copilot is supported as a session source.

### Supported tools

Claude Code, Cline, Windsurf, OpenHands, Gemini CLI, GitHub Copilot, Amp, Cursor, Codex, OpenCode, Kimi CLI

## Installation

### Script

```sh
curl -fsSL https://raw.githubusercontent.com/urmzd/anycontext/main/install.sh | sh
```

### Cargo

```sh
cargo install anycontext
```

### From source

```sh
git clone https://github.com/urmzd/anycontext
cd anycontext
cargo build --release
```

## Quick Start

```sh
# Teach every installed AI tool how to use anycontext
anycontext bootstrap

# Discover all resources and link to every detected tool
anycontext sync --adopt

# Launch the interactive TUI
anycontext

# Add a skill from GitHub and link to all tools
anycontext manage add owner/repo --all-tools

# Find the session where you asked about rate limiting
anycontext session search "rate limit" --role user --since 7d
```

## Usage

```
anycontext                                    # Launch interactive TUI
anycontext --help                             # What anycontext is, and how to use it
anycontext bootstrap                          # Install anycontext's usage skills into every tool
anycontext tools                              # Every supported tool, installed state, and paths
anycontext commands --format json             # Full command tree, machine-readable

# Status & sync
anycontext status                             # Show managed and unmanaged resources
anycontext status --fast                      # Skip broad filesystem scan
anycontext sync                               # Discover, adopt, link, and verify
anycontext sync --adopt                       # Auto-adopt all discovered resources

# Resource management
anycontext manage add <source>                # Add resource (path, git URL, owner/repo)
anycontext manage add <source> --all-tools    # Add and link to all detected tools
anycontext manage add <source> --kind agent   # Override auto-detected kind
anycontext manage remove <name>               # Remove a managed resource
anycontext manage transfer <name|path> --to <project>          # Copy into a project's .claude/skills
anycontext manage transfer <name> --to <project> --move        # Demote: copy into the project, drop from the store
anycontext manage transfer <name> --to . --from claude-code --tools codex  # Tool to tool in the same project
anycontext manage all --all-tools             # Adopt all discovered resources
anycontext manage list                        # List managed resources
anycontext manage list --dedup                # Show duplicate resources
anycontext manage link <name> <tool>          # Link a resource to a tool
anycontext manage unlink <name> <tool>        # Unlink a resource from a tool
anycontext manage validate [path]             # Validate a SKILL.md or AGENT.md
anycontext manage create <name> --kind skill  # Scaffold a new resource
anycontext manage update [name]               # Re-pull and refresh a resource (or all)
anycontext manage verify                      # Report what needs a person (missing, changed, edited copies)
anycontext manage verify --accept             # Accept current store state and update hashes
anycontext manage verify --repair             # Rewrite edited tool copies from the store (backed up first)
anycontext manage memory                      # Browse Claude Code memories
anycontext manage memory --type feedback      # Filter memories by type
anycontext manage memory --pull               # Pull tool memories into the shared store
anycontext manage memory --push               # Push shared memories back into tools

# Profiles: groups of skills and agents you can unload
anycontext profile create web style-brand ai-elements --description "Websites and UI"
anycontext profile list                       # Profiles, state and member counts
anycontext profile show web                   # Members and where each is linked
anycontext profile off web                    # Remove its links from every tool (store keeps the skills)
anycontext profile on web                     # Restore exactly the links that were there
anycontext profile add web <name>...          # Add members (skill:<name> / agent:<name> when a name is both)
anycontext profile remove web <name>...       # Take members out
anycontext profile delete web                 # Delete the profile; members are always linked again
anycontext profile apply                      # Make tool directories match the current state

# Project guidance and sync
anycontext project init --dry-run             # Preview missing guides and local evidence
anycontext project init --sessions "retries"  # Create drafts and list related user-message references
anycontext project check                      # Check completed guides and local links
anycontext project sync                       # Sync project instruction files to shared store
anycontext project status                     # Show project sync state
anycontext project desync <project>           # Stop auto-sync (synced copy stays but goes stale)
anycontext project remove <project>           # Delete the synced copy (originals untouched)

# Sessions
anycontext session archive                    # Save local JSON snapshots for all four tools
anycontext usage                               # Last 30 days: cost, effort, skill and tool calls
anycontext usage --since 7d --source claude    # One tool, one week
anycontext usage --since all --top 0 --format json  # Every row, all time, machine-readable
anycontext session archive codex              # Include compressed Codex transcripts
anycontext session search --archived "slack" --role user --format json
anycontext session import claude /path/to/session.json.zst  # Render a brief Markdown handoff
anycontext session find                       # Fuzzy-find a session across sources
anycontext session list                       # Newest sessions across every source
anycontext session list claude --limit 50     # List sessions for one source (claude, codex, copilot, gemini)
anycontext session search "rate limit" --role user      # Find what you actually asked, not the restatement
anycontext session search --source copilot --project anycontext --since 7d --format json
anycontext session search "cargo\s+build" --regex --hits 10 --context 400
anycontext session search --tool-used Bash --file src/mcp/mod.rs
anycontext session export copilot --last      # Export most recent session (Copilot is enriched)
anycontext session export claude <id>         # Export a specific session
anycontext session export claude --last -o f.md  # Write export to file
anycontext session policy                     # Show what context may be routed or synced
anycontext session sync claude codex --last   # Stage brief allowed context as a handoff for a target tool
anycontext session sync claude codex --last --context full  # Stage the explicit full transcript
anycontext session import codex handoff.md     # Import an external markdown handoff for a target tool
anycontext session active                      # Correlate active fleet panes with likely sessions
anycontext session route claude <pane> --last --dry-run  # Preview exactly what would be routed
anycontext session route claude <pane> --last --backend store  # Send brief allowed context to a fleet pane
anycontext session route-active <pane> --backend store  # Auto-pick the best session match for a pane
anycontext session route-fleet refactor-auth --dry-run  # Preview matched context routes for every agent in a fleet

# Fleets
anycontext fleet doctor                       # Show selected backend and availability
anycontext fleet start refactor-auth          # Create/adopt a fleet (auto backend)
anycontext fleet --backend store spawn refactor-auth api codex --name reviewer
anycontext fleet spawn refactor-auth api codex --name reviewer --worktree api --repo .
anycontext fleet --backend store send store:refactor-auth:reviewer-1 "Review the API diff"
anycontext fleet --backend store mark refactor-auth store:refactor-auth:reviewer-1 done --note "Review complete"
anycontext fleet --backend store event refactor-auth 'GUARDIAN[store:refactor-auth:reviewer-1]: needs-permission - "Approve edit?" - awaiting user decision'
anycontext fleet --backend tmux survey        # Survey active tmux panes through the native backend
anycontext fleet list refactor-auth           # List agents and states

# Worktrees
anycontext worktree list                      # List git worktrees for the current repo
anycontext worktree create api                # Create .worktrees/api from origin/HEAD or HEAD
anycontext worktree remove api                # Remove .worktrees/api and worktree-* branch

# MCP servers
anycontext mcp add sr --command sr --args "mcp serve"  # Register a stdio server in store + tool configs
anycontext mcp add docs --url https://example.com/mcp --type http  # Register a remote server
anycontext mcp add sr --command sr --tool github-copilot  # Register only in one tool
anycontext mcp list                           # Show canonical store + per-tool registrations
anycontext mcp doctor                         # Every MCP-capable tool: installed, path, dialect
anycontext mcp adopt                          # Pull tool-native servers into the canonical store
anycontext mcp adopt --project <dir> [--name <server>]  # Promote a project's .mcp.json servers to every tool
anycontext mcp link sr --all-tools            # Inject a stored server into all MCP-capable tools
anycontext mcp unlink sr --tool claude-code   # Remove from one tool config, keep the store
anycontext mcp remove sr                      # Remove everywhere: tool configs + canonical store
anycontext mcp sync                           # Link every stored server into all MCP-capable tools

# Plans
anycontext plans import gemini                 # Import Gemini CLI antigravity planning artifacts
anycontext plans list                          # List plans in the canonical store

# Permissions
anycontext permissions init                    # Scaffold ~/.agents/permissions.yml
anycontext permissions sync                    # Translate the profile into each tool's allowlist
anycontext permissions sync --dry-run          # Show what would change without writing
anycontext permissions show --tool claude-code # Show the profile and a tool's rendered allowlist

# Plugins
anycontext plugins list                        # Inventory installed Claude Code plugins
anycontext plugins export -o plugins.yml       # Export a portable plugin manifest

# Hooks
anycontext hooks add ./pre-commit.sh           # Copy a hook script into the canonical store
anycontext hooks list                          # Show canonical store + per-tool hooks
anycontext hooks link pre-commit.sh --all-tools  # Link a stored hook into tool hook dirs

# Cleanup
anycontext prune                              # Dry-run report of broken resources and stale symlinks
anycontext prune --yes                        # Actually remove them

# Maintenance
anycontext update                             # Update anycontext to the latest release
anycontext version                            # Print version

# Global flags
anycontext manage list --format json          # Machine-readable JSON (--format human|json is global)
anycontext manage list --by-hash              # Show only content duplicates (same hash)
anycontext manage list --by-name              # Show only name duplicates (same name, many locations)
```

## Configuration

### Storage

```
~/.agents/skills/<name>/SKILL.md    Shared skill store
~/.agents/agents/<name>.md          Shared agent store
~/.agents/projects/                 Synced project instruction files
~/.agents/memories/<project>/       Shared memory store
~/.agents/plans/<artifact>.md       Imported planning artifacts
~/.agents/sessions/<target>/        Portable session handoffs
~/.agents/fleets/<name>.json        Store-backed multi-agent fleet state
~/.agents/mcp/<name>.json           Canonical MCP server store
~/.agents/hooks/                    Lifecycle hook scripts
~/.agents/permissions.yml           Portable permission profile (on demand)
~/.agents/profiles.yml              Profiles: named groups of skills and agents (on demand)
~/.agents/plugins.yml               Exported plugin manifest (on demand)
~/.config/anycontext/config.yml      Inventory and discovery cache
```

### Profiles

Every linked skill is listed by each tool at the start of every session, used or not. A profile groups resources so the ones you are not using can be unloaded together.

```yaml
# ~/.agents/profiles.yml
version: 1
profiles:
  web:
    description: Websites and product UI
    skills: [style-brand, ai-elements]
  release:
    description: Cutting releases
    enabled: false          # starts off on every machine
    skills: [sync-release]
    agents: [releaser]
```

- A resource in no profile is always linked.
- A resource in several profiles stays linked while any one of them is on.
- `enabled` is the default for a machine that has not chosen. `profile on` and `profile off` record this machine's choice in the anycontext config, and that choice wins.
- Turning a profile off removes links and keeps their records. Turning it on recreates them with the same tool and strategy. A tool copy that was edited in place is left alone and reported by `manage verify`.
- `manage link` on a resource that is off records the link without creating it. The link appears when a profile turns on.
- `sync` applies the current state, so a `profiles.yml` deployed by a dotfile manager takes effect on the next sync.

### Discovery

`anycontext status` and `anycontext sync` scan two places:

- **Tool directories.** Known paths for each detected tool (e.g. `~/.claude/skills/`, `~/.gemini/agents/`).
- **Broad filesystem walk.** Walks from `$HOME` up to 6 levels deep, looking for `SKILL.md`, agent markdown files, `AGENTS.md`, `CLAUDE.md`, and `llms.txt`. It does not enter git repositories: a repo's skills and agents are project scoped, so moving one between scopes is explicit: `manage add <path>` promotes it to the global store, and `manage transfer` copies a resource into another project. Skipped with `--fast`.

Discovered resources appear as "unmanaged" in `anycontext status`. Use `sync --adopt` or `manage add <name>` to adopt them into the shared store.

### Linking

`manage link` copies resources from the shared store (`~/.agents/skills/foo`) into tool directories (e.g. `~/.claude/skills/foo`). Use `--symlink` to create a relative symlink instead of a copy, and `--all-tools` to link to every detected tool at once.

## Workspace crates

| Crate | Description |
|-------|-------------|
| [`anycontext`](crates/anycontext) | The CLI + TUI described in this README |
| [`anycontext-sdk`](crates/anycontext-sdk) | Rust SDK for bootstrapping AI-powered CLI tools: config and CLI scaffolding helpers |

## Roadmap

Cross-tool session sync, memory sync, MCP server management, permission profile sync, hook management, plugin tracking, and planning-artifact import have all shipped. See [docs/plans/roadmap.md](docs/plans/roadmap.md) for remaining future ideas.

## Agent Skill

anycontext ships its own usage skills, compiled into the binary and sourced from
[`crates/anycontext/skills/`](crates/anycontext/skills/):

| Skill | Teaches |
| --- | --- |
| [`anycontext`](crates/anycontext/skills/anycontext/SKILL.md) | when and how to drive the CLI |
| [`resource-conventions`](crates/anycontext/skills/resource-conventions/SKILL.md) | where every resource lives and what format it uses |

```sh
anycontext bootstrap              # write both into ~/.agents/skills and link them everywhere
anycontext bootstrap --tools claude-code,codex
```

Bootstrap is idempotent and never overwrites a same-named skill you brought
yourself unless you pass `--force`.

## License

[Apache-2.0](LICENSE)

### Portable agent models and context

Agent links are rendered copies so tool-specific metadata never changes the shared source.
Claude aliases remain valid in Claude Code. OpenCode uses `provider/model` IDs;
`inherit`, `sonnet`, `haiku`, and `opus` omit the OpenCode model to inherit the caller.
Use exact overrides for gateways instead of guessing provider prefixes:

```yaml
model: inherit
models:
  claude-code: anthropic/claude-haiku-5-5
  opencode: my-gateway/anthropic/claude-haiku-5-5
```

These IDs illustrate routing syntax, not model availability. Use IDs advertised by your
provider. OpenCode agents deploy to `~/.config/opencode/agents/`; Claude tool allowlists
are translated to OpenCode permissions. Unsupported vendor fields such as model fallback
arrays or tool lists require explicit translation and are rejected before writing.
Agent files are rendered even with `--symlink`; skills retain the requested strategy.

`sync` reconciles existing copies and repairs tracked links. It no longer links every
resource to every installed tool. Use `manage add --tools ...` or `manage link` to opt in;
`manage unlink` remains effective across syncs. Existing links are preserved. Keep agent
and skill descriptions short because tools include discovery metadata in their context.

For existing agent symlinks, unlink and re-link them to activate rendering. Back up legacy
`~/.opencode/agents` files before moving them out of discovery; OpenCode scans them too.
