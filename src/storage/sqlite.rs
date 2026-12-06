use anyhow::Result;
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

pub async fn connect(database_url: &str) -> Result<SqlitePool> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            genre TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL
        )"
    ).execute(&pool).await?;
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS project_continuity (
            project_id TEXT PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
            settings_json TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )"
    ).execute(&pool).await?;
    Ok(pool)
}
