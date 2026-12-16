---
name: anycontext
description: Bring your context to any AI coding tool with the anycontext CLI. It keeps skills, agents, MCP servers, memories, project guides and past sessions once in ~/.agents and links them into Claude Code, Codex, Copilot, Gemini, Cursor and others. Use when the user asks for any context on a topic or project (for example, got any context on the billing work?) and past sessions or memories may hold it, when they want to install or share a skill, register an MCP server everywhere, hand a session off to another tool, group skills into profiles and turn them on or off, find out why a skill is missing from a tool, or resolve an integrity warning.
---

# anycontext

`anycontext` keeps one canonical copy of your agent resources in `~/.agents/` and
renders them into explicitly selected AI coding tools. Register a resource once,
then choose its destinations with `manage link` or `manage add --tools`.

Run `anycontext --help` for the command map, or `anycontext commands --format json`
for the full tree as machine-readable JSON.

## Output format

Human-readable by default. Every command takes the **global** `--format json`
flag. There is no per-command `--json` flag.

```sh
anycontext status --format json
anycontext mcp list --format json
```

Progress chatter goes to stderr; `--format json` writes exactly one JSON
document to stdout, so it is always safe to pipe into `jq`.

## The canonical store

| Path | Holds |
| --- | --- |
| `~/.agents/skills/<name>/` | skills |
| `~/.agents/agents/<name>.md` | sub-agents |
| `~/.agents/mcp/<name>.json` | MCP server definitions |
| `~/.agents/hooks/` | lifecycle hook scripts |
| `~/.agents/memories/`, `projects/`, `plans/`, `sessions/` | synced-in copies |
| `~/.agents/permissions.yml` | portable permission profile |
| `~/.agents/profiles.yml` | profiles: named groups of skills and agents |

Tools get real copies of the store version by default; `--symlink` opts into
relative symlinks for skills. Agents are always rendered copies. Adoption never modifies or deletes the original.

## Start here

```sh
anycontext sync --adopt      # discover → adopt → repair selected links → verify
anycontext status            # what is managed, what is not
anycontext                   # interactive TUI
```

`sync` is the default entry point. It adopts untracked resources, re-copies
`local`-sourced ones from their origin, repairs tracked links without enabling resources in additional tools,
adopts MCP servers found in tool configs (a project `.mcp.json` stays project scoped),
refreshes tool copies that are behind the store, and reports integrity issues.

An integrity issue always needs a decision. Ordinary change does not raise one: `sync`
follows edits to project files and memories and updates made to the store by a dotfile
manager. What is left is one of three things:

| Issue | Fix |
|---|---|
| `is missing from the store` | `anycontext prune -y` drops the record and its dangling links |
| `has been modified outside anycontext` (a git or local resource) | `manage update <name>` to restore it, or `manage verify --accept --name <name>` to keep it |
| `(copy in <tool>) differs from the store` (edited in the tool directory) | move the edit into the store, or `manage verify --repair --name <name>` to rewrite the copy (the old copy is backed up) |

Edit a skill in the store or its origin, never in a tool directory.

## Skills and agents

```sh
anycontext manage add owner/repo --all-tools        # from GitHub
anycontext manage add ./my-skill --all-tools        # from a local path
anycontext manage add owner/repo#branch@subdir      # branch and subpath
anycontext manage transfer <name|path> --to <project>  # copy into a project (store or another project)
anycontext manage transfer <name> --to <project> --move  # demote from global to one project
anycontext manage transfer <name> --to . --from claude-code --tools codex  # tool to tool, same project
anycontext manage list                              # what is managed
anycontext manage link <name> <tool-slug>           # link one resource to one tool
anycontext manage verify                            # what needs a person; --repair rewrites edited copies
anycontext manage create <name> --kind skill        # scaffold from template
anycontext prune -y                                 # drop broken links
```

Kind is auto-detected; pass `--kind` only to override.

## Profiles: unload skills you are not using

A tool lists every linked skill at the start of every session, so each one costs
context whether or not it is used. A profile groups skills and agents by the
kind of work they serve. Turning it off removes their links from every tool. The
store keeps them, and turning it on restores the same links.

```sh
anycontext profile list                              # state and member counts
anycontext profile show <name>                       # members and where each is linked
anycontext profile create web style-brand ai-elements --description "Websites and UI"
anycontext profile off web                           # unload from every tool
anycontext profile on web                            # load again, same links as before
anycontext profile add web <name>                    # skill:<name> or agent:<name> when a name is both
```

- A resource in no profile is always linked. One in several profiles stays linked
  while any of them is on.
- **A skill you need is not available?** Run `anycontext profile list`. If its profile
  is off, `anycontext profile on <name>` brings it back. Turn it off again when the
  work is done if it was off before.
- Do not turn a profile off to work around a problem with one skill. Ask first: the
  user chose what loads.
- `enabled: false` in `~/.agents/profiles.yml` is the default for every machine;
  `profile on` and `profile off` record this machine's own choice.

## MCP servers

One definition, every tool, whatever dialect that tool speaks — `mcpServers`
JSON, Amp's `amp.mcpServers` key, Codex's `[mcp_servers.<name>]` TOML tables, or
OpenCode's `mcp` key. anycontext translates on write.

```sh
anycontext mcp add sr --command sr --args "mcp serve"      # stdio server
anycontext mcp add api --url https://mcp.example/sse --type http
anycontext mcp add sr --command sr --tool github-copilot   # one tool only
anycontext mcp list                                         # store + per-tool state
anycontext mcp doctor                                       # every target, path, dialect
anycontext mcp adopt                                        # pull tool-native servers into the store
anycontext mcp adopt --project <dir> --name <server>        # promote a project server to every tool
anycontext mcp sync                                         # push the store to every tool
anycontext mcp unlink sr --tool cursor                      # remove from one tool
anycontext mcp remove sr                                    # remove everywhere
```

`mcp doctor` is the first thing to run when a server is not showing up: it lists
every MCP-capable tool, whether it is installed, its config path, and its dialect.

## Finding past sessions

`session search` scans transcripts from Claude Code, Codex, GitHub Copilot, and
Gemini CLI. Filter before you read.

```sh
# What did I ask about rate limiting, in my own words only?
anycontext session search "rate limit" --role user

# Last week's Copilot work in one repo, as JSON
anycontext session search --source copilot --project anycontext --since 7d --format json

# Sessions that ran a specific tool, or touched a specific file
anycontext session search --tool-used Bash --limit 50
anycontext session search "panic" --file src/mcp/mod.rs

# Regex, more hits per session, wider excerpts
anycontext session search "cargo\s+build" --regex --hits 10 --context 400
```

| Flag | Effect |
| --- | --- |
| `--role user\|assistant\|system\|tool` | only match messages from these roles (`human` aliases `user`) |
| `--source claude\|codex\|copilot\|gemini` | restrict to one tool, repeatable |
| `--project <substr>` | match project name or cwd |
| `--file <substr>` | session touched a matching path |
| `--tool-used <name>` | session called that tool |
| `--since` / `--until` | `2026-01-31`, RFC 3339, or a relative age like `7d`, `24h` |
| `--limit` / `--hits` / `--context` | sessions returned, matches per session, excerpt width |
| `--regex`, `--case-sensitive`, `--full` | pattern mode, exact case, whole matched messages |

Every JSON result carries an `export_command`, so the follow-up is mechanical:

```sh
anycontext session search "flaky test" --role user --format json \
  | jq -r '.results[0].export_command' | sh
```

Other session verbs:

```sh
anycontext session archive                    # Save local JSON snapshots for all four tools
anycontext session archive codex              # Include compressed Codex transcripts
anycontext session search --archived "slack" --role user --format json
anycontext session import claude /path/to/session.json.zst  # Render a brief Markdown handoff
anycontext session list                    # newest sessions across all sources
anycontext session list --source claude --limit 50
anycontext session find                    # interactive fuzzy picker
anycontext session export claude --last -o handoff.md
anycontext session sync claude codex --last # portable handoff staged for another tool
```

## Usage statistics

`usage` answers "what did my agents cost, and what did they actually use?"
It reads every tool's transcripts and splits tokens and estimated cost by tool,
model, effort, project, and day. It counts calls per skill, subagent, MCP
server, tool, and slash command, and lists managed skills no session called.

```sh
anycontext usage                                # last 30 days, every tool
anycontext usage --since 7d --source claude
anycontext usage --project anycontext --format json
anycontext usage --since all --top 0            # all time, every row
```

Cost is an estimate at API list prices. Claude and OpenAI prices are built in. Add other
models to `~/.agents/pricing.yml` (USD per million tokens, keyed by model id
prefix), or their requests show as unpriced.

## Scaffold project guidance

Run `anycontext project init --dry-run --format json` in the project root.
Review existing instructions, the linked repository files and recent commits. For an unresolved decision, add `--sessions "topic"` to search local user messages.
Check the referenced messages against tests and accepted decisions. Omit private details and transcript text from documentation.

Run `anycontext project init` to create missing files. Apply suggested links to existing AGENTS.md without replacing prior instructions.
Record goals and boundaries in PRODUCT.md, interaction and recovery in DESIGN.md, and ownership and checks in ARCHITECTURE.md.
Replace the questions with supported decisions, remove draft notices and run `anycontext project check`.
Review factual drift separately. Keep uncertain claims out of the guides.

## Everything else

```sh
anycontext project sync                 # AGENTS.md / CLAUDE.md / llms.txt into the store
anycontext manage memory --pull         # pull tool memories into ~/.agents/memories
anycontext permissions init && anycontext permissions sync
anycontext hooks add ./on-stop.sh && anycontext hooks link on-stop.sh --all-tools
anycontext plugins export
anycontext worktree create <name>       # <repo>/.worktrees/<name>
anycontext fleet doctor                 # multi-agent fleet backend check
```

## Gotchas

- `--format json` is global and must be accepted anywhere, but only commands that
  produce data emit JSON; action commands report progress on stderr.
- `manage add` skips a name that already exists — first installed wins. Remove it
  first to replace it.
- A tool counts as installed when any of its config directories exists. Run
  `anycontext mcp doctor` to see what anycontext thinks is present.
- Adoption is non-destructive: originals are never edited or deleted, and a
  definition already in the store wins over a tool-native or project one.
- The inventory is `config.yml` in the OS config directory:
  `~/Library/Application Support/anycontext/` on macOS, `~/.config/anycontext/` on Linux.
  Read state with `anycontext status --format json` instead of parsing that file.
- When a dotfile manager deploys `~/.agents/`, register resources from the deployed
  tree (`manage add ~/.agents/skills/<name>`), never from the manager's source
  directory, and edit the skill in that source. `sync` then follows the change.
- Before scripting against `--format json`, print one document and read its keys.
  Do not guess field names.
