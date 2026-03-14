# task-cli

A minimal, fast command-line task manager written in Rust. Tasks are stored locally as JSON — no accounts, no network, no friction.

---

## Overview

`task-cli` is a portfolio project that demonstrates idiomatic Rust patterns for real-world CLI tooling:

- **Structured argument parsing** with [`clap`](https://docs.rs/clap) using the derive API
- **Typed serialization / deserialization** with [`serde`](https://docs.rs/serde) and `serde_json`
- **Propagated error handling** with `Result<T, E>` — no `unwrap` in production paths
- **Single-responsibility module design** across focused, independently-testable units
- **Unit and integration-style tests** covering data integrity and file-system round-trips

---

## Features

- Add tasks with a title
- List all tasks with their completion status
- Mark a task as done
- Delete a task by ID
- Data persists automatically between sessions
- Zero configuration — works immediately after installation

---

## Installation

**Prerequisites:** Rust 1.70 or later — install via [rustup](https://rustup.rs).

### Build from source

```bash
git clone https://github.com/your-username/task-cli.git
cd task-cli
cargo build --release
```

The compiled binary is placed at `target/release/task`.

### Install globally

```bash
cargo install --path .
```

This places `task` in `~/.cargo/bin/`, which is on your `$PATH` after a standard Rust installation.

---

## Usage

### Add a task

```bash
task add "Write unit tests"
```

```
Tarea agregada: [1] Write unit tests
```

### List all tasks

```bash
task list
```

```
[1] ✓ Write unit tests
[2] ○ Review pull request
[3] ○ Update documentation
```

| Symbol | Meaning   |
|:------:|-----------|
| `✓`    | Completed |
| `○`    | Pending   |

### Mark a task as done

```bash
task done 2
```

```
Tarea 2 marcada como completada.
```

### Delete a task

```bash
task delete 3
```

```
Tarea 3 eliminada.
```

### Get help

```bash
task --help
task <subcommand> --help
```

---

## Data Storage

Tasks are persisted as a pretty-printed JSON file at:

```
~/.task-cli/tasks.json
```

The directory is created automatically on first use. The format is intentionally human-readable:

```json
[
  {
    "id": 1,
    "title": "Write unit tests",
    "done": true
  },
  {
    "id": 2,
    "title": "Review pull request",
    "done": false
  }
]
```

---

## Project Structure

```
src/
├── main.rs      # Entry point — parses CLI args and dispatches to commands
├── cli.rs       # CLI contract defined as Rust types via clap's derive API
├── task.rs      # Task data model with unit tests
└── storage.rs   # JSON persistence — load, save, and default path resolution
```

`main.rs` is intentionally thin: it owns only the top-level `match` and the error-exit path. All domain logic lives in the modules it coordinates.

---

## Design Decisions

### clap with the derive API

Commands and arguments are defined as plain Rust `struct` and `enum` types, annotated with `#[derive(Parser)]` and `#[derive(Subcommand)]`. This keeps the CLI contract co-located with the types that represent it, and lets the compiler enforce completeness at compile time — any unhandled command variant is a compile error, not a runtime panic.

### Result-based error propagation

All fallible operations return `Result<T, String>`. The `run()` function in `main.rs` collects errors up the call stack using the `?` operator, and `main()` handles the final exit — keeping each function focused on its happy path and error handling uniform.

### JSON as the storage format

`serde_json` was chosen for simplicity and human-readable output. Given that the data model is small and entirely local, a heavier storage layer (SQLite, binary formats) would introduce unnecessary complexity without meaningful benefit at this scope.

### Auto-incrementing IDs

New task IDs are derived from the current maximum ID in the list (`max + 1`). This avoids a UUID dependency, keeps IDs short and user-facing, and is predictable: a user who inspects the JSON file will always understand the state of the system.

---

## Running Tests

```bash
cargo test
```

The test suite covers:

| Module       | Test                          | What it verifies                                  |
|--------------|-------------------------------|---------------------------------------------------|
| `task.rs`    | `new_task_is_not_done`        | New tasks are created with `done: false`          |
| `task.rs`    | `task_serializes_to_json`     | All fields round-trip through `serde_json`        |
| `storage.rs` | `load_returns_empty_on_miss`  | Missing file returns an empty list, not an error  |
| `storage.rs` | `save_and_load_roundtrip`     | All fields survive a write-read cycle             |

---

## License

This project is released under the [MIT License](LICENSE).
