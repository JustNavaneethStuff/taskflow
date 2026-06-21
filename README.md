# Taskflow

A command-line task manager — my first Rust project. Built to learn the language fundamentals while producing something real enough to put on a resume and GitHub.

## Why this project?

Rust is popular in systems programming, backend services, CLI tools, and anywhere performance and safety matter. This project starts with basics and layers in intermediate patterns recruiters recognize:

- **Ownership & borrowing** — passing `&Task` vs `&mut TaskStore`
- **Structs & enums** — modeling domain data with `Task`, `Priority`, `Status`
- **Traits** — custom `TaskRepository`, plus std traits: `Display`, `FromStr`, `Ord`
- **Generics** — `TaskService<R: TaskRepository>` decouples logic from storage
- **Builder pattern** — `NewTask::builder().title(...).priority(...).build()`
- **Iterator pipelines** — `filter` → `collect` → `sort_by` in `TaskStore::query`
- **Integration tests** — full CLI workflows in `tests/workflow.rs`
- **Ecosystem crates** — `clap`, `serde`, `thiserror`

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

On Windows, Rust needs the MSVC linker. Use the included helper script:

```powershell
cd RustProject1
.\cargo.bat test
.\cargo.bat run -- add "Learn Rust traits" --priority high
.\cargo.bat run -- list --sort priority
.\cargo.bat run -- search "traits"
.\cargo.bat run -- done 1
.\cargo.bat run -- stats
```

If `cargo build` fails with `cannot open file 'msvcrt.lib'`, install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **"Desktop development with C++"** workload.

## Commands

| Command | Example | Description |
|---------|---------|-------------|
| `add` | `taskflow add "Buy groceries" -p low` | Create a new task |
| `list` | `taskflow list --status pending --sort priority` | Show tasks with filters and sorting |
| `search` | `taskflow search "rust"` | Find tasks by title (case-insensitive) |
| `done` | `taskflow done 2` | Mark a task complete |
| `remove` | `taskflow remove 3` | Delete a task |
| `stats` | `taskflow stats` | Show totals |

## Project structure

```
src/
├── main.rs        # Entry point
├── lib.rs         # Module root
├── cli.rs         # CLI parsing and output (uses Display trait)
├── models.rs      # Domain types, builder, query pipeline
├── service.rs     # Generic TaskService<R: TaskRepository>
├── repository.rs  # TaskRepository trait + JsonFileRepository
├── storage.rs     # Low-level JSON file I/O
└── error.rs       # Custom error types

tests/
└── workflow.rs    # Integration tests (full CLI lifecycle)
```

## Rust concepts map

Read the source in this order:

1. **`models.rs`** — `Display`, `FromStr`, `Ord`, builder pattern, iterator queries
2. **`repository.rs`** — defining your own trait; abstraction over storage
3. **`service.rs`** — generics with trait bounds (`TaskService<R: TaskRepository>`)
4. **`cli.rs`** — dependency injection via `run_with_repository` (testable CLI)
5. **`tests/workflow.rs`** — integration testing without mocking frameworks

### Key snippets to study

**Custom trait for swappable storage:**

```rust
pub trait TaskRepository {
    fn load(&self) -> Result<TaskStore>;
    fn save(&self, store: &TaskStore) -> Result<()>;
}
```

**Generic service layer:**

```rust
pub struct TaskService<R: TaskRepository> {
    repository: R,
    store: TaskStore,
}
```

**Iterator pipeline with sorting:**

```rust
let mut tasks: Vec<&Task> = self.tasks.iter()
    .filter(|task| query.status.is_none_or(|s| task.status == s))
    .filter(|task| /* search match */)
    .collect();
tasks.sort_by(|a, b| b.priority.cmp(&a.priority));
```

**Builder pattern:**

```rust
NewTask::builder()
    .title("Learn generics")
    .priority(Priority::High)
    .build()
```

## Data storage

Tasks are saved as JSON to:

- Windows: `%LOCALAPPDATA%\taskflow\tasks.json`
- Fallback: `./tasks.json` in the current directory

## Running tests

```powershell
.\cargo.bat test
```

14 tests: 12 unit tests (inline with source) + 2 integration tests.

## Ideas for project #2

- Add a `SqliteRepository` implementing `TaskRepository`
- Add due dates (`chrono` crate)
- Build a TUI with `ratatui`
- Expose tasks over HTTP with `axum`

## License

MIT — use freely for learning and portfolio work.
