# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-08-03

First release.

### Added

- Five test modes: timed (`--time`), fixed word count (`--words`), file drill (`--file`),
  code snippets (`--code`), and untimed zen mode (`--zen`). Modes are mutually exclusive;
  running bare opens an interactive menu.
- Terminal UI built on ratatui and crossterm, with Menu, Test, Results, and History screens.
  The alternate screen and raw mode are restored on panic.
- Live keyboard widget that underlines the next expected key, highlights the shift needed for
  capitals in advance, and flashes each keypress with a decaying blink.
- Text pane with real word wrapping and a scrolling three-line viewport that follows the cursor.
- Metrics engine derived entirely from the keystroke log, independent of the terminal:
  net WPM, raw WPM, accuracy over all keystrokes, consistency from the standard deviation of
  per-second WPM samples, and per-key hit/miss counts with mean inter-keystroke latency.
- SQLite persistence via rusqlite (bundled) across three tables: sessions, per-second WPM
  samples, and per-key stats. The database lives in the OS application-data directory by
  default; override with `--db` or the `RTYPER_DB` environment variable.
- `stats`, `history`, and `export` subcommands. `export` emits CSV or JSON.
- Embedded corpora: English 1k and 5k word lists, plus code snippets for Rust, Python,
  JavaScript, Go, and SQL stored as TOML records.

[0.1.0]: https://github.com/Hengborann-Moul/RTyper/releases/tag/v0.1.0
