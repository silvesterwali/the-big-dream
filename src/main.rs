use sqlx::SqlitePool;
use std::sync::Arc;
use the_big_dream::{AppState, repository, routes};

#[tokio::main]
async fn main() {
    // make sure the database is exists
    dotenv::dotenv().ok();
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = SqlitePool::connect(&database_url).await.unwrap();
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to to migration");

    let repo = Arc::new(repository::user_repo::SqliteUserRepository { pool });
    let state = Arc::new(AppState { user_repo: repo });

    let app = routes::create_routes(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:4000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
