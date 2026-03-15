use axum::{
    Router,
    routing::{get, post},
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::trace::{
    DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer,
};

use crate::{AppState, handlers};

/// Creates and configures all application routes
pub fn create_routes(state: Arc<AppState>) -> Router {
    Router::new()
        .nest("/api", user_routes())
        .nest("/api", auth_routes())
        .with_state(state)
        .layer(
            ServiceBuilder::new()
                .layer(
                    TraceLayer::new_for_http()
                        .make_span_with(
                            DefaultMakeSpan::new().level(tracing::Level::INFO),
                        )
                        .on_request(
                            DefaultOnRequest::new().level(tracing::Level::INFO),
                        )
                        .on_response(
                            DefaultOnResponse::new()
                                .level(tracing::Level::INFO),
                        ),
                )
                .into_inner(),
        )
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

fn auth_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/login", post(handlers::auth_handlers::login_handler))
        .route("/logout", post(handlers::auth_handlers::logout_handler))
        .route("/me", get(handlers::auth_handlers::me))
}
