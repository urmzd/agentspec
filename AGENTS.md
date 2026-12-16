# AGENTS.md

## Identity

`anycontext` is a Rust CLI + TUI for managing portable agent resources across AI coding tools: skills, agents, MCP servers, sessions, project configs/instruction files, memories, `llms.txt`, plans, permission profiles, hooks, and plugin manifests.

## Architecture

Cargo workspace with two published crates: `crates/anycontext` (the CLI + TUI binary, fully synchronous) and `crates/anycontext-sdk` (a standalone SDK for bootstrapping AI-powered CLI tools: config and CLI scaffolding helpers; not consumed by the binary).

Anchors, all under `crates/anycontext/src/`: the canonical IR is the `Resource` type and 8 `ResourceKind`s in `ir.rs`; every vendor format converts to/from it through the `Adapter` trait defined in `adapters/mod.rs`. AI tools are described by the `CodingTool` trait and the `define_tool!` macro in `tools/mod.rs`, which also declares each tool's `McpDialect` (where and in what format it stores MCP servers). Live inventory state (`Config`, `TrackedResource`, SHA-256 hashing as the lock) lives in `inventory.rs`; `lockfile.rs` is legacy `.skill-lock.json` serde kept for migration only. Each CLI command maps to one module under `ops/` (clap definitions in `cli.rs`), session read adapters and the session IR live under `session/`, usage statistics (raw per-tool token scanners, the Claude price table, aggregation) under `usage/`, ratatui screens under `tui/screens/`, sentinel-keyed JSON settings edits (permissions) in `jsonfile.rs`, and MCP under `mcp/` (`mod.rs` owns the canonical store and fan-out, `dialect.rs` translates one stored definition into each tool's native format). Use `rg` on a trait or type name to find the matching implementations.

## Linking Mechanism

Resources live in the shared store (`~/.agents/skills/`, `~/.agents/agents/`). Tools get real copies of the store version by default; `--symlink` opts into relative symlinks instead. Adoption never modifies or deletes originals: a resource adopted from a non-store location records that location as its `local` source, and `sync` re-copies source -> store -> tool links.

**`manage add <source> --all-tools`** resolves the source (local path, `owner/repo`, or git URL with optional `#branch@subpath`), copies to shared store, then copies into every installed tool's directory. Existing names are skipped (first-installed wins).

**`sync`** pipeline:
1. **Reconcile** -- adopts existing links on disk that aren't tracked in config (handles links created by older versions or external tools)
2. **Refresh** -- re-copies `local`-sourced resources from their origins into the store
3. **Link** -- repairs missing tool copies only for explicitly tracked destinations; does not expand to new tools
4. **Reconcile** -- applies ordinary change so it never reads as an integrity issue (`ops/reconcile.rs`): recorded hashes follow observed files (project configs, `llms.txt`, memories, plans) and store updates to `discovered` resources, records for observed files that are gone are dropped, and tool copies that still match what anycontext last wrote are rewritten when the store moves on
5. **Verify** -- reports only what needs a person (`ops/verify.rs`): a resource missing from the store, a `git` or `local` resource whose store copy changed, or a tool copy edited in place

Each copy link records the hash of what anycontext wrote there (`ResourceLink::hash`). That baseline is what separates a stale copy (safe to rewrite) from an edited one (never overwritten by `sync`; `manage verify --repair` backs it up, then rewrites it).

**Relative symlinks** (the `--symlink` strategy) are computed via `pathdiff::diff_paths()` so they survive home directory moves. Example: `~/.claude/skills/my-skill` -> `../../.agents/skills/my-skill`.

## Profiles

A profile is a named group of skills and agents (`profiles.rs` holds the model, `ops/profile.rs` the commands). Definitions live in `~/.agents/profiles.yml`; which profiles are on for this machine lives in `Config::profile_state`, falling back to each profile's `enabled` default. A resource is active when it is in no profile or in one that is on.

`ops::profile::apply` is the only code that acts on that state. For an inactive resource it removes each tool link and marks the record `ResourceLink::suspended`; for an active one it recreates suspended links with the recorded strategy. It runs after every `profile` command and inside `sync`. Everything else that walks links must treat a suspended link as absent on purpose: `ensure_all_links` does not repair it, `refresh` does not write to it, and `link` records a new link as suspended instead of creating it when the resource is off.

## Commands

```sh
just check     # fmt + clippy + test
just ci        # fmt + clippy + build + test
just run       # cargo run
cargo build    # debug build
```

Top-level CLI commands: `manage`, `status`, `sync`, `session`, `usage`, `project`, `prune`, `profile`, `mcp`, `plans`, `permissions`, `plugins`, `hooks`, `fleet`, `worktree`, `bootstrap`, `tools`, `commands`, `update`, `version`. The only output-format flag is the global `--format human|json` (default `human`).

`bootstrap`, `tools`, and `commands` are the discovery surface: `bootstrap` writes the skills bundled via `include_str!` from `crates/anycontext/skills/` into the store and links them into every tool, `tools` reports what anycontext sees installed, and `commands` dumps the clap tree (JSON for agents, an indented list for people). Keep `Cli`'s `long_about` in `cli.rs` accurate when the concepts change — it is the first thing both humans and agents read.

## Code Style

- Rust 2024 edition
- `cargo fmt` + `cargo clippy -- -D warnings`
- Conventional commits (enforced by pre-commit hook)
- Minimize allocations; prefer `&str` over `String` in function signatures

## Adding a New Vendor Adapter

1. Create `crates/anycontext/src/adapters/<vendor>.rs`
2. Implement the `Adapter` trait (`parse`, `emit`, `validate`)
3. Register in `crates/anycontext/src/adapters/mod.rs` (add a `match` arm in `adapter_for_path()`)
4. Add corresponding `CodingTool` impl in `crates/anycontext/src/tools/mod.rs` via `define_tool!` macro
5. Add an anonymized fixture under `crates/anycontext/tests/fixtures/` and extend the conformance suite (`src/adapters/conformance_tests.rs`, or `src/session/adapters/conformance_tests.rs` for session parsers): a golden snapshot in `tests/snapshots/` plus the `parse(emit(parse(f))) == parse(f)` round-trip case. Snapshot diffs are reviewable contract changes; regenerate deliberately with `INSTA_UPDATE=always cargo test`.

## Adding a New AI Tool

1. Add one line in `crates/anycontext/src/tools/mod.rs` using the `define_tool!` macro
2. Add it to `all_tools()` vec
3. If the tool hosts MCP servers, give it an `mcp:` target. Reuse an existing `McpDialect`
   when the format matches; a genuinely new format needs a new variant plus read/write/remove
   arms in `mcp/dialect.rs` and a round-trip test there. Never invent a config path — leave
   `mcp` unset rather than guessing.

## Bundled Skills

The skills `bootstrap` ships live in `crates/anycontext/skills/`, **inside the published
package**, not at the workspace root. `cargo publish` builds from a tarball containing only
the crate directory, so an `include_str!` reaching above it compiles locally and then fails
at release time. The `Package` CI job runs `cargo publish --dry-run` on every PR to catch
that class of break before a tag is cut.

## MCP Dialects

One canonical definition per server lives in `~/.agents/mcp/<name>.json` in the `mcpServers`
shape. `mcp/dialect.rs` translates it on write and back on read, so `mcp add` fans out to
every MCP-capable tool at once. Codex is edited through `toml_edit` so user comments and
formatting survive. `mcp doctor` prints the resolved table; `mcp adopt` pulls tool-native
servers back into the store.
