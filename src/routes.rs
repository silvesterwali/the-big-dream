use axum::{
    Router,
    routing::{get, post},
};
use std::sync::Arc;

use crate::{AppState, handlers};

/// Creates and configures all application routes
pub fn create_routes(state: Arc<AppState>) -> Router {
    Router::new().nest("/api", user_routes()).with_state(state)
}

/// User-related routes
fn user_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/users", get(handlers::user_handler::get_users_handler))
        .route("/users", post(handlers::user_handler::create_user_handler))
        .route(
            "/users/{id}",
            get(handlers::user_handler::get_user_by_id_handler),
        )
}
