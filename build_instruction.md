# Building RTyper — A Beginner's Guide

This guide takes you from a fresh clone to a running program, then explains how the code is
organized so you can make your first change.

No Rust experience is assumed. If you have never compiled a Rust program before, start at step 1
and follow along in order.

- **Part 1 — Get it running**: install the tools, build, run, test.
- **Part 2 — How the code is organized**: what lives where, and where to make your first change.

For what the app *does* once it runs — every flag, and how the typing scores are defined — see
[`README.md`](README.md).

---

## Part 1 — Get it running

### Step 1 — Install what you need

**Rust and Cargo.** Rust is a compiled language, so the source code in this repo has to be turned
into an executable before you can run it. Two names to know:

- **`rustup`** — installs and updates Rust itself. You will type this rarely.
- **`cargo`** — Rust's build tool and package manager. This is what you'll actually use every day:
  it downloads dependencies, compiles the project, runs the tests.

Install both at once with `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download and run the installer from <https://rustup.rs> instead.

Close and reopen your terminal so it picks up the new tools, then check they're there:

```bash
cargo --version
```

You should see something like `cargo 1.97.1`. **The version must be 1.95 or newer.** Three things
push the floor up: RTyper uses Rust "edition 2024", which needs 1.85; `ratatui` — the library that
draws the interface — needs 1.88; and the build script that compiles the bundled SQLite needs 1.95.
If your version is older, update it:

```bash
rustup update
```

**A C compiler.** RTyper stores your typing history in a SQLite database, and it builds SQLite from
its original C source code as part of the build. That means you need a C compiler on your machine
even though RTyper itself contains no C. The upside is that you *don't* need to install SQLite
separately — it comes along for the ride.

| Your system | Command |
|---|---|
| macOS | `xcode-select --install` |
| Debian / Ubuntu | `sudo apt install build-essential` |
| Fedora | `sudo dnf groupinstall "Development Tools"` |
| Windows | Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) and tick **Desktop development with C++** |

### Step 2 — Get the code

```bash
git clone https://github.com/Hengborann-Moul/RTyper.git
cd RTyper
```

If you have SSH keys set up with GitHub, you can use
`git clone git@github.com:Hengborann-Moul/RTyper.git` instead.

Every command from here on assumes you are inside the `RTyper` directory.

### Step 3 — Build it

```bash
cargo build
```

**This first build is slow — expect one to three minutes.** Cargo is doing two things: downloading
the eleven libraries RTyper depends on (each one is called a *crate* in Rust), and compiling SQLite
from C source. Neither happens again. Later builds only recompile what you changed and usually
finish in a couple of seconds.

When it finishes you'll see `Finished dev profile` and the executable will be sitting at
`target/debug/rtyper`. The whole `target/` directory is generated output — it is deliberately
excluded from git, and you can delete it any time.

### Step 4 — Run it

```bash
cargo run
```

That opens RTyper's menu. Press `Ctrl-C` to quit.

To pass options to RTyper, you need a `--` separator first:

```bash
cargo run -- --time 60
```

**This trips up almost everyone.** The rule is: anything *before* `--` is an option for cargo,
anything *after* `--` is passed through to RTyper. Without the separator, cargo tries to interpret
`--time` as one of its own options and fails with an error about an unexpected argument.

### Step 5 — Try the different modes

```bash
cargo run -- --time 60        # type for 60 seconds
cargo run -- --words 50       # type 50 words
cargo run -- --code rust      # type a Rust code snippet
cargo run -- --file notes.txt # type the contents of your own file
cargo run -- --zen            # untimed, no word limit
```

Pick one — they're mutually exclusive, and combining two gives you an error explaining the conflict.

While a test is running:

| Key | What it does |
|---|---|
| `Esc` | Finish the run early and see your results |
| `Ctrl-C` | Quit immediately (your terminal is restored properly) |
| `Tab` | Retry the same text |
| `Enter` | Get a new text |
| `h` | View your history |

### Step 6 — Run the tests

```bash
cargo test
```

This compiles the project in test mode and runs all 44 tests. They cover the scoring engine, the
database layer, and the on-screen keyboard rendering.

Every test runs offline and none of them need a real terminal, so they work anywhere — including
inside an editor, over SSH, or in CI. If they pass, your setup is correct.

To run just a subset, pass part of a test name:

```bash
cargo test session
```

### Step 7 — Check your work before committing

Two commands catch the vast majority of problems before anyone else sees them:

```bash
cargo fmt
cargo clippy -- -D warnings
```

`cargo fmt` reformats your code to the standard Rust style — it edits files in place, so run it and
commit the result. Use `cargo fmt --check` instead if you only want to know whether anything is
misformatted without changing it.

`cargo clippy` is Rust's linter. It catches suspicious patterns the compiler allows but that are
usually mistakes. The `-D warnings` part means "treat every warning as an error", so the command
fails loudly rather than letting problems slide.

### Step 8 — Build the real binary

Everything so far produced a *debug build*: it compiles quickly but runs slowly, because the
compiler skips optimizations to save time. For a build you'd actually use day to day, ask for a
*release build*:

```bash
cargo build --release
```

This takes longer to compile but produces a much faster program, at `target/release/rtyper`. Run it
directly:

```bash
./target/release/rtyper --words 25
```

That file is self-contained. The word lists and code snippets in `assets/` are baked *into* the
executable at compile time, so you can copy it to another machine or another folder and it will
still work with no `assets/` directory in sight.

### Step 9 — Install it on your PATH

```bash
cargo install --path .
```

This builds a release binary and copies it to `~/.cargo/bin/`, which `rustup` already added to your
PATH. Now `rtyper` works from any directory, no `cargo run` needed:

```bash
rtyper --time 30
rtyper stats
```

### Step 10 — Know where your data lives

RTyper saves each finished session to a SQLite database. By default it goes in your operating
system's standard application-data folder — you don't have to manage it, and it survives rebuilds.

You can point RTyper at a different file two ways:

```bash
rtyper --db ./scratch.db          # per command
export RTYPER_DB=./scratch.db     # for the whole shell session
```

**Useful while developing:** use `--db ./scratch.db` so your experiments don't clutter your real
typing history. Files ending in `.db` are already gitignored, so a stray scratch database will never
get committed by accident.

RTyper also reads an optional `config.toml` from your OS config directory, which can set
`default_duration`, `theme`, and `layout`. Point it somewhere else with the `RTYPER_CONFIG`
environment variable.

### Troubleshooting

| Symptom | What's wrong | Fix |
|---|---|---|
| `edition2024 is required`, `not supported by the following packages`, or `cannot find macro cfg_select` | Your Rust is older than 1.95 | `rustup update` |
| `linker 'cc' not found`, or errors mentioning `cc`/`link.exe` | No C compiler for the bundled SQLite | Install the C toolchain from step 1 |
| `cargo run --time 60` gives "unexpected argument" | Missing separator | Use `cargo run -- --time 60` |
| First build seems frozen | SQLite is compiling from source | Wait it out — it only happens once |
| Screen looks garbled or overlapping | Not a real terminal, or the window is too small | Run in an actual terminal app, not an editor's output pane; make the window bigger |
| Something is broken and you can't explain it | Stale build artifacts | `cargo clean`, then `cargo build` |

---

## Part 2 — How the code is organized

About 3,100 lines of Rust across five areas. Here's how to navigate them.

### Start at `src/main.rs`

It is short on purpose, and it's the map for everything else. It:

1. parses the command line (`src/cli.rs`),
2. loads your config file (`src/config.rs`),
3. works out which database to use,
4. then branches — a subcommand like `stats`, `history`, or `export` goes to `src/stats/`, while no
   subcommand at all launches the interactive app via `tui::run`.

### The directory map

| Path | What's in it |
|---|---|
| `src/cli.rs` | Every flag and subcommand, declared with the `clap` library |
| `src/config.rs` | Loads `config.toml`; decides where the database file goes |
| `src/corpus/` | Where practice text comes from — `words.rs`, `code.rs`, `file.rs` |
| `src/engine/` | The scoring core — `keystroke.rs`, `session.rs`, `metrics.rs` |
| `src/storage/` | SQLite — `schema.rs` (tables), `queries.rs` (SQL), `mod.rs` (the `Storage` type) |
| `src/stats/report.rs` | Printed output for `stats` / `history` / `export` |
| `src/tui/` | The interactive terminal app |
| `assets/` | Word lists and code snippets, compiled into the binary |

**`src/corpus/`** — all three text sources implement a shared `TextSource` trait, so the rest of the
program asks for text without caring whether it came from a word list, a code snippet, or one of
your own files.

**`src/engine/`** — the heart of the project, and deliberately built to know nothing about
terminals. `keystroke.rs` defines the record of a single keypress, `session.rs` holds the
`TypingSession` that tracks your progress through the text, and `metrics.rs` turns the keystroke log
into WPM, accuracy, and consistency numbers.

**`src/tui/`** — "TUI" means text user interface: a full-screen app drawn with characters instead of
pixels, built here with the `ratatui` library. `mod.rs` switches the terminal into raw mode (where
your program receives every keypress directly instead of waiting for Enter) and — importantly —
guarantees it switches back on the way out, even on error. `event.rs` reads key events, `app.rs` is
the state machine deciding which screen you're on, and `widgets/` holds the individual pieces:
`text_pane`, `keyboard/`, `metrics_bar`, `results`, and `history`.

### Follow one keypress all the way through

This is the path that makes the whole layout click:

```
you press a key
  → src/tui/event.rs      reads the raw terminal event
  → src/tui/app.rs        routes it to the active screen
  → TypingSession         records a Keystroke and advances the cursor
  → (when the test ends)
  → Metrics               computes WPM, accuracy, consistency from the keystroke log
  → Storage               writes the session into SQLite
  → (later)
  → src/stats/report.rs   reads it back for `rtyper stats`
```

The key design decision: **every score is derived from the keystroke log, not from the screen.**
That's why the engine has no terminal dependency at all, and why so much of it can be tested without
ever drawing anything.

### Where the tests live

There is no `tests/` folder. In Rust, unit tests conventionally live in the same file as the code
they exercise, inside a `#[cfg(test)] mod tests` block at the bottom — `#[cfg(test)]` means "only
compile this when running tests", so test code never ends up in the shipped binary.

Eight files have them, including `src/engine/metrics.rs`, `src/engine/session.rs`, and
`src/tui/widgets/keyboard/layout.rs`. If you change one of those files, scroll to the bottom to see
what behavior is already pinned down.

### Where to make your first change

Roughly easiest to hardest:

1. **Add a new code language.** Create a TOML file in `assets/code/` modeled on the existing ones,
   then add one `include_str!` line to the `SNIPPETS` array in `src/corpus/code.rs`. Nothing else
   needs to change — not the renderer, not the scoring.

2. **Change what's on screen.** Everything visual lives in `src/tui/widgets/`. Each widget is
   self-contained, so you can adjust one without touching the others.

3. **Change how scoring works.** `src/engine/metrics.rs`. It has golden tests that lock in the
   current numbers, so run `cargo test` afterwards — a failure there means you changed a score, which
   might be exactly what you intended, or might be a bug.

4. **Store something new about each session.** Add the column in `src/storage/schema.rs`, then
   update the SQL in `src/storage/queries.rs`. The schema uses `CREATE TABLE IF NOT EXISTS`, so give
   some thought to how existing databases will pick up your change.

Whatever you touch, finish with the same three commands:

```bash
cargo fmt
cargo test
cargo clippy -- -D warnings
```
