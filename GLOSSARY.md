# Rust glossary (todo-app)

Quick reference for Rust terms used in this project, with JS/TS comparisons where it helps.

---

## Types & data

| Rust                    | JS/TS comparison                                                                                                                                                                                              | In this project                                                                                       |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| **`struct`**            | Like a class (data only) or a TS interface / type for shape. No methods on the type itself—those go in `impl` blocks.                                                                                         | `Task`, `TodoList`                                                                                    |
| **`Vec<T>`**            | Like `Array<T>` — growable, heap-allocated list.                                                                                                                                                              | `TodoList.tasks`, return type of `default_tasks()`                                                    |
| **`impl Into<String>`** | "Anything that can be turned into a string" — e.g. `&str`, `String`. Like `string \| { toString(): string }` in TS.                                                                                           | Parameter type in `Task::new(title, done)` so you can pass `"Learn Rust"` or `String::from(...)`.     |
| **`String` vs `&str`**  | `String` = owned, growable text (like a `string` in JS). `&str` = read-only view of string data (e.g. a literal `"hello"`). You often take `&str` and convert to `String` with `.into()` or `String::from()`. | `Task.title` is `String`; we pass `"Learn Rust"` (`&str`) and it becomes `String` via `title.into()`. |

---

## Visibility & modules

| Rust                              | JS/TS comparison                                                                                                   | In this project                             |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------ | ------------------------------------------- |
| **`pub`**                         | Like `export` — makes the item visible outside the current module.                                                 | `pub struct Task`, `pub fn default_tasks()` |
| **`mod todo;`**                   | Declares a module (like a file/namespace). Similar to `import './todo'` but the file defines what's in the module. | `mod todo;` in `main.rs`                    |
| **`use todo::{Task, TodoList};`** | Like `import { Task, TodoList } from './todo'` — bring names into scope.                                           | Imports from `todo.rs`                      |

---

## Functions & methods

| Rust                               | JS/TS comparison                                                                                                                                                                   | In this project                                                         |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| **`fn`**                           | Function keyword (like `function` in JS).                                                                                                                                          | All functions in the app                                                |
| **`impl Type { ... }`**            | Like defining methods on a class, or a namespace of functions that take `this`/`self`.                                                                                             | `impl Task`, `impl TodoList`                                            |
| **`Self`**                         | The type being implemented. Like referring to the class name inside a class in TS.                                                                                                 | `Self { title, done }` in `Task::new`                                   |
| **`fn new(...) -> Self`**          | Rust's constructor idiom. No `constructor` keyword; you write an associated function (often `new`) that returns `Self`. Like a class constructor or `static create(...)` in JS/TS. | `Task::new("Learn Rust", false)`                                        |
| **`self` / `&self` / `&mut self`** | Receiver: like `this`. `&self` = read-only borrow, `&mut self` = mutable borrow.                                                                                                   | Used when we add methods that operate on a `TodoList` (e.g. `add_task`) |

---

## Macros & common syntax

| Rust                          | JS/TS comparison                                                                                                                              | In this project                                         |
| ----------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| **`vec![a, b, c]`**           | Macro that creates a `Vec` — like `[a, b, c]` for an array in JS.                                                                             | Building the default task list                          |
| **`#[derive(Debug, Clone)]`** | Attribute that auto-implements traits. No direct JS equivalent; like code generation.                                                         | On `Task` so we can print and clone it                  |
| **`println!("...", ...)`**    | Macro for formatted print. Like `console.log` with `%s`-style placeholders.                                                                   | Printing the todo list                                  |
| **`//!` and `///`**           | Doc comments. `//!` = docs for the _containing_ item (module, crate). `///` = docs for the _next_ item (struct, fn). Like JSDoc `/** ... */`. | At top of `todo.rs` and above `Task`, `Task::new`, etc. |
| **`#[...]`**                  | Attribute: metadata or instructions for the compiler. Apply to the next item.                                                                 | `#[derive(Debug, Clone)]` on `Task`.                    |

---

## Variables and control flow

| Rust                            | JS/TS comparison                                                                                   | In this project                                   |
| ------------------------------- | -------------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| **`let`**                       | Binds a variable (immutable by default). Like `const` in JS; use `let mut` for mutable.            | `let tasks = ...`, `let status = if ...`          |
| **`for x in iter`**             | Loop over an iterator. Like `for (const x of arr)` in JS.                                          | `for (i, task) in tasks.iter().enumerate()`       |
| **`if ... else` as expression** | In Rust, `if`/`else` can produce a value (no semicolon in the branch). Like a ternary `c ? a : b`. | `let status = if task.done { "✓" } else { " " };` |

---

## Names and paths

| Rust     | JS/TS comparison                                                                                                 | In this project                                                          |
| -------- | ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| **`::`** | Path separator for namespaced items: types, associated functions, modules. Like `.` for static members in JS/TS. | `TodoList::default_tasks()`, `Task::new(...)`, `chrono::{DateTime, Utc}` |

---

## Iteration & references

| Rust               | JS/TS comparison                                                                                                             | In this project                                  |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| **`.iter()`**      | Returns an iterator over references to items (like `.values()` or iterating array without mutating).                         | `tasks.iter()` in `main`                         |
| **`.enumerate()`** | Like `array.forEach((item, i) => ...)` or `entries()` — yields `(index, item)`.                                              | `for (i, task) in tasks.iter().enumerate()`      |
| **`&` (in types)** | Reference / borrow — "view" without ownership. Like passing a reference in JS, but Rust enforces one writer or many readers. | `iter()` yields `&Task`; we don't move the tasks |

---

## Ownership (high level)

| Rust                        | JS/TS comparison                                                                                                                |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| **Ownership**               | In Rust, each value has one owner. No direct JS equivalent; JS uses a garbage collector and shared references everywhere.       |
| **Borrowing**               | `&T` = read-only borrow, `&mut T` = exclusive mutable borrow. In JS you don't think about this; in Rust the compiler checks it. |
| **No `null` / `undefined`** | Use `Option<T>` (`Some(x)` or `None`) instead. Like `T \| null` in TS but type-safe and explicit.                               |

---

## Cargo commands (CLI)

| Command                     | What it does                                                                                      |
| --------------------------- | ------------------------------------------------------------------------------------------------- |
| **`cargo build`**           | Compile the project (output in `target/debug/`). Like `npm run build` or `tsc`.                   |
| **`cargo run`**             | Build (if needed) and run the binary. Like `npm start` or `node .`.                               |
| **`cargo check`**           | Type-check and lint without producing an executable. Faster than full build. Like `tsc --noEmit`. |
| **`cargo add <crate>`**     | Add a dependency to `Cargo.toml` (e.g. `cargo add chrono`). Like `npm install <pkg>`.             |
| **`cargo test`**            | Run tests. Like `npm test`.                                                                       |
| **`cargo clean`**           | Delete the `target/` folder (full clean rebuild next time).                                       |
| **`cargo build --release`** | Optimized build for production (output in `target/release/`).                                     |

---

## Editor tip: Rust Analyzer restart

- **Command**: `Rust Analyzer: Restart server`
- **Where**: Command palette (Cursor/VS Code) → press `Cmd+Shift+P` on macOS, then type the command.
- **Use case**: If your code builds (`cargo check` passes) but you still see **stale red squiggles**, missing symbols, or wrong types after a refactor/rename, restarting the Rust Analyzer server usually refreshes the editor’s diagnostics.

---

## File layout and project terms

- **`main.rs`** — entry point, like `index.js` or `main.ts`.
- **`todo.rs`** — `mod todo;` makes this the `todo` module; `pub` items are the "exports."
- **`Cargo.toml`** — manifest: package name, version, dependencies. Like `package.json`.
- **crate** — a Rust package (library or binary). This project is a binary crate named `todo-app`.

---

## Errors you might see

| Code                          | Meaning                                  | Typical fix                                                                      |
| ----------------------------- | ---------------------------------------- | -------------------------------------------------------------------------------- |
| **E0432**                     | Unresolved import / crate not found.     | Add the dependency: `cargo add <crate>` and ensure `use` path is correct.        |
| **E0061**                     | Wrong number of arguments to a function. | Check the function signature and add or remove arguments.                        |
| **unused import / dead_code** | Warning: something is never used.        | Remove the import or use the item; or prefix with `_` to silence (e.g. `_task`). |

---

If you add more terms as we go, we can extend this file.
