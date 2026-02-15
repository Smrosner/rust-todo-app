# todo-app (Rust + SQLite)

A tiny command-line todo app written in Rust. Tasks are persisted to a local SQLite database.

## Requirements

- Rust toolchain (`cargo`, `rustc`)

Notes:

- SQLite is provided via `rusqlite`'s **`bundled`** feature, so you don't need a separate system SQLite install.

## Run

From the project root:

```bash
cargo run -- --help
```

## Commands

All commands can be run via Cargo while developing:

```bash
# Add a task
cargo run -- add "Buy milk"

# List tasks (pending only; default)
cargo run -- list

# List all tasks (done + pending)
cargo run -- list --all

# List done tasks only
cargo run -- list --done

# Mark a task done by id
cargo run -- complete 1

# Delete a task by id
cargo run -- delete 1
```

## Database

- **Default DB file**: `./todo.db` (created automatically)
- **Override path**:

```bash
cargo run -- --db my-todos.db add "Task stored in my-todos.db"
cargo run -- --db my-todos.db list --all
```

### Schema (auto-created)

```sql
CREATE TABLE IF NOT EXISTS tasks (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  title      TEXT NOT NULL,
  done       INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
```

## Build

```bash
cargo build
```

To run the compiled binary directly:

```bash
./target/debug/todo-app list --all
```
