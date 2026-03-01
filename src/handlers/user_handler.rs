use axum::{
    extract::{Json, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde_json::json;
use validator::Validate;

use crate::utils::response::ApiResponse;
use crate::utils::validation_error::validation_error_map;
use crate::{AppState, domain::user::CreateUser};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct UserQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub search: Option<String>,
}

pub async fn create_user_handler(
    State(state): State<Arc<AppState>>,
    payload: Result<Json<CreateUser>, axum::extract::rejection::JsonRejection>,
) -> impl IntoResponse {
    // convert the extractor result to payload or send json error object
    let payload = match payload {
        Ok(Json(p)) => p,
        Err(err) => {
            // parsing the JSON failed; send in the same `message`/`errors` shape
            let body = json!({
                "message": "validation failed",
                "errors": {
                    "body": [err.body_text()]
                }
            });
            return (StatusCode::BAD_REQUEST, Json(body)).into_response();
        }
    };

    // run derive-generated validation and respond early if it fails
    if let Err(errors) = payload.validate() {
        let body = json!({
            "message": "validation failed",
            "errors": validation_error_map(&errors),
        });

        return (StatusCode::BAD_REQUEST, Json(body)).into_response();
    }

    match state.user_repo.find_by_email(&payload.email).await {
        Ok(Some(_)) => {
            return (
                StatusCode::CONFLICT,
                Json(ApiResponse::<()>::ok("Email already exists", ())),
            )
                .into_response();
        }
        Err(e) => {
            eprintln!("Error checking email: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::ok("Failed to validate email", ())),
            )
                .into_response();
        }
        Ok(None) => {}
    }

    match state.user_repo.find_by_username(&payload.username).await {
        Ok(Some(_)) => {
            return (
                StatusCode::CONFLICT,
                Json(ApiResponse::<()>::ok("Username already exists", ())),
            )
                .into_response();
        }
        Err(e) => {
            eprintln!("Error checking username: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::ok("Failed to validate username", ())),
            )
                .into_response();
        }
        Ok(None) => {}
    }

    match state.user_repo.create(payload).await {
        Ok(user) => (
            StatusCode::CREATED,
            Json(ApiResponse::ok("User created successfully", user)),
        )
            .into_response(),
        Err(e) => {
            eprintln!("Error creating user: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::ok("Failed to create user", ())),
            )
                .into_response()
        }
    }
}

pub async fn get_users_handler(
    State(state): State<Arc<AppState>>,
    Query(params): Query<UserQuery>,
) -> impl IntoResponse {
    let page = params.page.unwrap_or(1);
    let per_page = params.per_page.unwrap_or(25);
    let search = params.search.clone();

    let total = match state.user_repo.count_all(search.clone()).await {
        Ok(count) => count,
        Err(e) => {
            eprintln!("Error counting users: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::ok("Failed to count users", ())),
            )
                .into_response();
        }
    };

    match state.user_repo.find_all(page, per_page, search).await {
        Ok(users) => (
            StatusCode::OK,
            Json(ApiResponse::paginated(
                "Users fetched successfully",
                users,
                total,
                page,
                per_page,
            )),
        )
            .into_response(),
        Err(e) => {
            eprintln!("Error fetching users: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::ok("Failed to fetch users", ())),
            )
                .into_response()
        }
    }
}

pub async fn get_user_by_id_handler(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> impl IntoResponse {
    match state.user_repo.find_by_id(id).await {
        Ok(Some(user)) => (
            StatusCode::OK,
            Json(ApiResponse::ok("User fetched successfully", user)),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::ok("User not found", ())),
        )
            .into_response(),
        Err(e) => {
            eprintln!("Error fetching user by id: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::ok("Failed to fetch user", ())),
            )
                .into_response()
        }
    }
}
