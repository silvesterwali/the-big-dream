use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::{AppState, domain::user::CreateUser};

use std::sync::Arc;

pub async fn create_user_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateUser>,
) -> impl IntoResponse {
    match state.user_repo.create(payload).await {
        Ok(user) => (StatusCode::CREATED, Json(user)).into_response(),
        Err(e) => {
            eprintln!("Error creating user: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to create user")
                .into_response()
        }
    }
}

pub async fn get_users_handler(
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    match state.user_repo.find_all().await {
        Ok(users) => (StatusCode::OK, Json(users)).into_response(),
        Err(e) => {
            eprintln!("Error fetching users: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch users")
                .into_response()
        }
    }
}

pub async fn get_user_by_id_handler(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> impl IntoResponse {
    match state.user_repo.find_by_id(id).await {
        Ok(Some(user)) => (StatusCode::OK, Json(user)).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "User not found").into_response(),
        Err(e) => {
            eprintln!("Error fetching user by id: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch user")
                .into_response()
        }
    }
}
