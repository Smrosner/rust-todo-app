//! Minimal SQLite persistence for todo tasks.
//!
//! This module is intentionally small and synchronous (no async) to keep the app beginner-friendly.

use std::path::Path;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};

use crate::todo::Task;

/// Open (or create) the SQLite database at `db_path`.
pub fn open(db_path: &Path) -> Result<Connection> {
    Connection::open(db_path).with_context(|| format!("open sqlite db at {}", db_path.display()))
}

/// Ensure the schema exists (create tables if missing).
pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS tasks (
          id         INTEGER PRIMARY KEY AUTOINCREMENT,
          title      TEXT NOT NULL,
          done       INTEGER NOT NULL DEFAULT 0,
          created_at TEXT NOT NULL
        );
        "#,
    )
    .context("create tasks table")?;
    Ok(())
}

/// Insert a new task (done=false) and return the new row id.
pub fn insert_task(conn: &Connection, title: &str) -> Result<i64> {
    let created_at = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO tasks (title, done, created_at) VALUES (?1, 0, ?2)",
        params![title, created_at],
    )
    .context("insert task")?;
    Ok(conn.last_insert_rowid())
}

#[derive(Debug, Clone, Copy)]
pub enum ListFilter {
    PendingOnly,
    DoneOnly,
    All,
}

/// Fetch tasks from the database.
pub fn list_tasks(conn: &Connection, filter: ListFilter) -> Result<Vec<Task>> {
    let where_sql: &str = match filter {
        ListFilter::PendingOnly => "WHERE done = 0",
        ListFilter::DoneOnly => "WHERE done = 1",
        ListFilter::All => "",
    };

    let sql = format!(
        "SELECT id, title, done, created_at FROM tasks {where_sql} ORDER BY done ASC, id DESC"
    );

    let mut stmt = conn.prepare(&sql).context("prepare list query")?;
    let rows = stmt
        .query_map([], |row| {
            let id: i64 = row.get(0)?;
            let title: String = row.get(1)?;
            let done_int: i64 = row.get(2)?;
            let created_at_str: String = row.get(3)?;
            Ok((id, title, done_int != 0, created_at_str))
        })
        .context("query tasks")?;

    let mut tasks = Vec::new();
    for row in rows {
        let (id, title, done, created_at_str) = row.context("read task row")?;
        let created_at_fixed =
            DateTime::parse_from_rfc3339(&created_at_str).context("parse created_at")?;
        let created_at: DateTime<Utc> = created_at_fixed.with_timezone(&Utc);
        tasks.push(Task::with_id(id, title, done, created_at));
    }

    Ok(tasks)
}

/// Mark a task as complete. Returns true if a row was updated.
pub fn complete_task(conn: &Connection, id: i64) -> Result<bool> {
    let changed = conn
        .execute("UPDATE tasks SET done = 1 WHERE id = ?1", params![id])
        .context("complete task")?;
    Ok(changed > 0)
}

/// Delete a task. Returns true if a row was deleted.
pub fn delete_task(conn: &Connection, id: i64) -> Result<bool> {
    let changed = conn
        .execute("DELETE FROM tasks WHERE id = ?1", params![id])
        .context("delete task")?;
    Ok(changed > 0)
}

