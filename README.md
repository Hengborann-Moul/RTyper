# RTyper

RTyper is a terminal typing trainer for developers. It drills English words and code syntax,
shows the next key on a live keyboard, and stores each completed session in SQLite.

## Install

Requires Rust 1.95 or newer. SQLite is compiled in, so there is no system library to install —
but the build script that compiles it is what sets that floor. There are no prebuilt binaries;
install from [crates.io](https://crates.io/crates/rtyper) with cargo:

```text
cargo install rtyper
```

To build from a local checkout instead:

```text
git clone https://github.com/Hengborann-Moul/RTyper.git
cd RTyper
cargo install --path .
```

Either way you get an `rtyper` binary on your `PATH`. To build without installing, use
`cargo build --release` and run `target/release/rtyper`.

New to Rust? [`build_instruction.md`](build_instruction.md) walks through the toolchain setup
from scratch and explains how the code is organized.

## Run

```text
cargo run
cargo run -- --time 60
cargo run -- --words 50
cargo run -- --file notes.txt
cargo run -- --code rust
cargo run -- --zen
```

The bare command opens a menu. During a test, `Esc` finishes the run and `Ctrl-C` exits while
restoring the terminal. Results support `Tab` to retry, `Enter` for another text, and `h` for
history.

## History and Export

```text
rtyper stats
rtyper stats --last 20
rtyper stats --keys
rtyper history --since 30d
rtyper export --format csv
rtyper export --format json
```

The database defaults to the RTyper application-data directory. Set `RTYPER_DB` or pass `--db`
to use another SQLite file.

## Metrics

The engine is terminal-independent and derives all scores from the keystroke log:

- Net WPM is gross WPM minus uncorrected errors.
- Raw WPM includes every typed character.
- Accuracy counts all keystrokes, including backspaces.
- Consistency uses the standard deviation of per-second WPM samples.
- Per-key rows aggregate hits, misses, and mean inter-keystroke latency.

## Development

```text
cargo fmt --check
cargo test
cargo clippy -- -D warnings
```

Embedded corpora are under `assets/words` and `assets/code`. Code snippets are TOML records, so
new language drills can be added without changing the renderer or scoring engine.

## License

MIT. See [`LICENSE`](LICENSE).
