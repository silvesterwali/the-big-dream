use sqlx::SqlitePool;
use std::sync::Arc;
use the_big_dream::{AppState, repository::user_repo::SqliteUserRepository};

/// Setup test database and return app state
pub async fn setup_test_app() -> Arc<AppState> {
    // Load .env file
    dotenv::dotenv().ok();

    // each invocation gets its own brand‑new in‑memory database;
    // even if a test panics, the pool (and the file backing it) is
    // dropped and the next call starts fresh.
    let pool = SqlitePool::connect(":memory:").await.unwrap();

    // run the migrations against the ephemeral database
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations on test database");

    // no need to delete rows – there aren’t any yet

    let repo = Arc::new(SqliteUserRepository { pool });
    Arc::new(AppState { user_repo: repo })
}
