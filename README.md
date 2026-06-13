# Taskflow

A command-line task manager — my first Rust project. Built to learn the language fundamentals while producing something real enough to put on a resume and GitHub.

## Why this project?

Rust is popular in systems programming, backend services, CLI tools, and anywhere performance and safety matter. This project is intentionally small, but it touches the concepts interviewers and recruiters look for in early Rust experience:

- **Ownership & borrowing** — passing `&Task` vs `&mut TaskStore`
- **Structs & enums** — modeling domain data with `Task`, `Priority`, `Status`
- **Pattern matching** — `match` on commands and filter states
- **`Result` & `Option`** — explicit error handling instead of exceptions
- **Traits** — `Serialize`/`Deserialize`, `Default`, `From`
- **Modules** — separating CLI, models, storage, and errors
- **Tests** — unit tests alongside the code
- **Ecosystem crates** — `clap`, `serde`, `thiserror` (industry-standard choices)

## Quick start

### Prerequisites

Install Rust via [rustup](https://rustup.rs/):

```powershell
winget install Rustlang.Rustup
```

Then restart your terminal and verify:

```powershell
rustc --version
cargo --version
```

### Build & run

On Windows, Rust needs the MSVC linker. Open a **Developer Command Prompt** or use the included helper script:

```powershell
cd RustProject1
.\cargo.bat test
.\cargo.bat run -- add "Learn Rust ownership" --priority high
.\cargo.bat run -- list
.\cargo.bat run -- done 1
.\cargo.bat run -- stats
```

If `cargo build` fails with `cannot open file 'msvcrt.lib'`, install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **"Desktop development with C++"** workload, then use `cargo.bat` or a Developer Command Prompt.

On macOS/Linux, plain `cargo` works:

```bash
cargo build
cargo test
cargo run -- add "Learn Rust ownership" --priority high
```

## Commands

| Command | Example | Description |
|---------|---------|-------------|
| `add` | `taskflow add "Buy groceries" -p low` | Create a new task |
| `list` | `taskflow list --status pending` | Show tasks (all, pending, or done) |
| `done` | `taskflow done 2` | Mark a task complete |
| `remove` | `taskflow remove 3` | Delete a task |
| `stats` | `taskflow stats` | Show totals |

## Project structure

```
src/
├── main.rs      # Entry point — parses CLI args and delegates to the library
├── lib.rs       # Module root (enables testing without running the binary)
├── cli.rs       # clap argument parsing and user-facing output
├── models.rs    # Task, Priority, Status, TaskStore business logic
├── storage.rs   # JSON file persistence
└── error.rs     # Custom error types with thiserror
```

## Rust concepts map

Read the source in this order if you're learning:

1. **`models.rs`** — Start here. Plain structs and methods. No I/O, no CLI noise.
2. **`error.rs`** — How Rust represents failures with `enum` + `thiserror`.
3. **`storage.rs`** — File I/O, `?` operator for error propagation, serde.
4. **`cli.rs`** — Wiring it together; see how `&mut store` lets you modify in place.
5. **`main.rs`** — Thin entry point; the pattern used in real Rust binaries.

### Key snippets to study

**Borrowing a reference instead of cloning:**

```rust
fn print_task_added(task: &Task) { ... }
```

**Why `add_task` returns an owned `Task` (not `&Task`):**

Rust's borrow checker prevents using `store` mutably and immutably at the same time. Returning a reference from `add_task` would block `save_default_store(&store)` until that reference goes out of scope. Returning an owned copy avoids the conflict — a classic beginner lesson!

**`Option` for "maybe found":**

```rust
pub fn mark_done(&mut self, id: u32) -> Option<&Task>
```

**`Result` with the `?` operator:**

```rust
let contents = fs::read_to_string(path)?;
let store = serde_json::from_str(&contents)?;
```

## Data storage

Tasks are saved as JSON to:

- Windows: `%LOCALAPPDATA%\taskflow\tasks.json`
- Fallback: `./tasks.json` in the current directory

## Running tests

```powershell
cargo test
```

Tests live next to the code they verify (`#[cfg(test)]` modules). This is idiomatic Rust — no separate `tests/` folder needed for unit tests.

## Ideas for project #2

Once you're comfortable here, good next steps:

- Add due dates (`chrono` crate)
- Add tags or categories
- Build a simple TUI with `ratatui`
- Expose tasks over HTTP with `axum`
- Replace JSON with `sqlite` via `rusqlite`

## License

MIT — use freely for learning and portfolio work.
