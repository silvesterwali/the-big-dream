use sqlx::SqlitePool;
use std::sync::Arc;
use the_big_dream::{AppState, repository::user_repo::SqliteUserRepository};

/// Setup test database and return app state
pub async fn setup_test_app() -> Arc<AppState> {
    // Load .env file
    dotenv::dotenv().ok();

    // Use test database URL from .env
    let database_url = std::env::var("DATABASE_TEST_URL")
        .expect("DATABASE_TEST_URL must be set in .env");

    // Connect to test database
    let pool = SqlitePool::connect(&database_url).await.unwrap();

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations on test database");

    // Clear existing data
    sqlx::query("DELETE FROM users").execute(&pool).await.ok();

    let repo = Arc::new(SqliteUserRepository { pool });
    Arc::new(AppState { user_repo: repo })
}
