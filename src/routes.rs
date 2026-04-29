use axum::{
    Router,
    routing::{get, post},
};
use axum_login::AuthManagerLayerBuilder;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::trace::{
    DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer,
};
use tower_sessions::{MemoryStore, SessionManagerLayer};

use crate::{AppState, domain::auth::Backend, handlers};

/// Creates and configures all application routes
pub fn create_routes(state: Arc<AppState>) -> Router {
    // Session store (in-memory; swap for a persistent store in production)
    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store);

    // Auth backend backed by the same user repository
    let backend = Backend {
        user_repo: Arc::clone(&state.user_repo),
    };
    let auth_layer =
        AuthManagerLayerBuilder::new(backend, session_layer).build();

    Router::new()
        .nest("/api", user_routes())
        .nest("/api", auth_routes())
        .with_state(state)
        .layer(auth_layer)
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
