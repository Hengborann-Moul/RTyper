# AGENTS.md

## Build & run gotchas

**The `--` separator.** Cargo args go before `--`, app args go after:
```
cargo run -- --time 60          # right
cargo run --time 60              # wrong — cargo eats it
```

**C compiler required.** SQLite is compiled from bundled C source (rusqlite `bundled` feature).
On Windows you need Visual Studio Build Tools with "Desktop development with C++".
First build is slow (SQLite compiles once); subsequent builds are fast.

**MSRV is 1.95.** Set by ratatui (≥1.88) and the SQLite build script. CI enforces it.

## Quality gate (run in this order before committing)

```
cargo fmt
cargo test
cargo clippy -- -D warnings
```

CI runs `cargo fmt --all --check` + same test and clippy on ubuntu/macOS/Windows.
MSRV job runs `cargo check --locked --all-targets` at exactly the version in `Cargo.toml`.

## Testing

**Tests live in the same file as the code**, in `#[cfg(test)] mod tests` blocks at the bottom.
There is no `tests/` directory.

**Filter tests by substring** (not `--`):
```
cargo test session         # runs tests whose names contain "session"
cargo test golden          # runs golden-metric tests
```

**Engine tests are pure logic** — no terminal, no I/O. `tempfile` (dev-dependency) is available
for storage tests that need a real SQLite file.

**Golden tests exist in `src/engine/metrics.rs`.** If you change scoring logic and those fail,
you either broke scoring or need to update the golden values — know which one before proceeding.

## Architecture (single crate, not a workspace)

| Directory | Role |
|---|---|
| `src/cli.rs` | Clap-derived flags and subcommands. Test modes are mutually exclusive (`conflicts_with_all`). |
| `src/config.rs` | Reads optional `config.toml` from OS config dir (`RTYPER_CONFIG` to override). DB path: `--db` flag or `RTYPER_DB` env or OS data dir. |
| `src/corpus/` | `TextSource` trait implemented by `words.rs`, `code.rs`, `file.rs`. |
| `src/engine/` | Scoring core — terminal-independent. `session.rs` (keystroke log), `metrics.rs` (WPM/accuracy/consistency). |
| `src/storage/` | SQLite via rusqlite. `schema.rs` defines tables, `queries.rs` has SQL, `mod.rs` wraps `Connection`. Schema uses `CREATE TABLE IF NOT EXISTS` — mind migrations. |
| `src/tui/` | ratatui + crossterm. `mod.rs` switches terminal to raw mode and guarantees restore (including on panic). |
| `src/stats/report.rs` | Print output for `stats`/`history`/`export` subcommands. |
| `assets/` | Word lists (`.txt`) and code snippets (`.toml`), **compiled into the binary** via `include_str!`. |

**Key design invariant:** all scores are derived from the keystroke log, not from screen state.
That's why the engine has zero terminal dependencies and most of it is testable without a TUI.

**Adding a new code language:** create a TOML file in `assets/code/`, add one `include_str!` entry
to `src/corpus/code.rs`. No renderer or scoring changes needed.

## Release process

Releases are tag-driven (`.github/workflows/release.yml`):
- Tag must match `Cargo.toml` version: tag `v0.1.0` implies `version = "0.1.0"`.
- CI verifies the match, publishes to crates.io, then creates a GitHub release using the
  relevant `CHANGELOG.md` section as release notes.
- No prebuilt binaries are published — users install via `cargo install rtyper`.
- `Cargo.toml` `exclude` field skips `graphify-out/` and `build_instruction.md` from the crate.

## Environment

- **`RTYPER_DB`** — override the SQLite database path.
- **`RTYPER_CONFIG`** — override the config file path.
- `.db`, `.sqlite`, `.sqlite3` files are gitignored — use `--db ./scratch.db` for development.

## Knowledge graph

`graphify-out/` contains a parsed knowledge graph of the codebase.
For focused architecture questions, query it instead of grepping raw files.
