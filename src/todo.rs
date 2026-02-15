//! Todo domain types.

use chrono::{DateTime, Utc};

/// A single todo task row.
#[derive(Debug, Clone)] // Auto-implement Debug (for printing) and Clone (for copying the struct)
pub struct Task {
    pub id: i64, // Database identifier (SQLite INTEGER PRIMARY KEY)
    pub title: String, // What the task says (owned string, not a reference)
    pub done: bool,    // true = completed, false = not done
    pub created_at: DateTime<Utc>, // When the task was created (UTC)
}

impl Task {
    /// Build a task that already exists in the database (has a real id).
    pub fn with_id(id: i64, title: impl Into<String>, done: bool, created_at: DateTime<Utc>) -> Self {
        Self {
            id,
            title: title.into(),
            done,
            created_at,
        }
    }
}
