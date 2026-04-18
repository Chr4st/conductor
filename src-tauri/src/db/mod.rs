pub mod models;

use anyhow::Context;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::str::FromStr;
use tauri::{AppHandle, Manager};

static POOL: std::sync::OnceLock<SqlitePool> = std::sync::OnceLock::new();

pub async fn init(app: &AppHandle) -> anyhow::Result<()> {
    let app_dir = app
        .path()
        .app_data_dir()
        .context("failed to get app data dir")?;
    std::fs::create_dir_all(&app_dir)?;

    let db_path = app_dir.join("conductor.db");
    let db_url = format!("sqlite:{}?mode=rwc", db_path.display());

    let options = SqliteConnectOptions::from_str(&db_url)?
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .create_if_missing(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .context("failed to connect to sqlite")?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS sessions (
            id TEXT PRIMARY KEY,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            title TEXT,
            status TEXT NOT NULL DEFAULT 'active'
        )"
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS messages (
            id TEXT PRIMARY KEY,
            session_id TEXT NOT NULL REFERENCES sessions(id),
            role TEXT NOT NULL,
            model TEXT NOT NULL,
            content TEXT NOT NULL,
            tokens_in INTEGER,
            tokens_out INTEGER,
            cost_usd REAL,
            latency_ms INTEGER,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )"
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS token_usage (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            model TEXT NOT NULL,
            date TEXT NOT NULL,
            tokens_in INTEGER NOT NULL DEFAULT 0,
            tokens_out INTEGER NOT NULL DEFAULT 0,
            cost_usd REAL NOT NULL DEFAULT 0,
            UNIQUE(model, date)
        )"
    )
    .execute(&pool)
    .await?;

    POOL.set(pool).map_err(|_| anyhow::anyhow!("pool already initialized"))?;
    tracing::info!("database initialized at {}", db_path.display());
    Ok(())
}

pub fn pool() -> &'static SqlitePool {
    POOL.get().expect("database not initialized — call db::init first")
}
