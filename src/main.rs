//! Entry point: SQLite-backed todo CLI.

mod cli;
mod db;
mod todo;

use anyhow::Result;
use clap::Parser;

use crate::cli::{Cli, Command};
use crate::db::ListFilter;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let conn = db::open(&cli.db)?;
    db::init(&conn)?;

    match cli.command {
        Command::Add { title } => {
            let id = db::insert_task(&conn, &title)?;
            println!("Added task #{id}: {title}");
        }
        Command::List { done, all } => {
            let filter = if all {
                ListFilter::All
            } else if done {
                ListFilter::DoneOnly
            } else {
                ListFilter::PendingOnly
            };

            let tasks = db::list_tasks(&conn, filter)?;
            if tasks.is_empty() {
                println!("(no tasks)");
                return Ok(());
            }

            for task in tasks {
                let status = if task.done { "✓" } else { " " };
                let date_str = task.created_at.format("%Y-%m-%d");
                println!("  {} [{}] {}  ({})", task.id, status, task.title, date_str);
            }
        }
        Command::Complete { id } => {
            let changed = db::complete_task(&conn, id)?;
            if changed {
                println!("Completed task #{id}");
            } else {
                println!("No task with id #{id} found");
            }
        }
        Command::Delete { id } => {
            let changed = db::delete_task(&conn, id)?;
            if changed {
                println!("Deleted task #{id}");
            } else {
                println!("No task with id #{id} found");
            }
        }
    };

    Ok(())
}
