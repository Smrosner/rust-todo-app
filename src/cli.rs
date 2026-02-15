//! Command-line parsing for the todo app.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "todo-app", version, about = "A tiny SQLite-backed todo CLI")]
pub struct Cli {
    /// Path to the SQLite database file
    #[arg(long, default_value = "todo.db")]
    pub db: PathBuf,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Add a new task
    Add {
        /// The task title (wrap in quotes if it contains spaces)
        title: String,
    },

    /// List tasks
    List {
        /// Show completed tasks only
        #[arg(long, conflicts_with = "all")]
        done: bool,

        /// Show all tasks (done + not done)
        #[arg(long)]
        all: bool,
    },

    /// Mark a task as complete
    Complete {
        /// The task id
        id: i64,
    },

    /// Delete a task
    Delete {
        /// The task id
        id: i64,
    },
}

