use axum::{extract::Json, http::StatusCode, response::IntoResponse};

use crate::{
    domain::auth::{AuthSession, Credentials},
    utils::response::ApiResponse,
};

pub async fn login_handler(
    auth_session: AuthSession,
    payload: Result<Json<Credentials>, axum::extract::rejection::JsonRejection>,
) -> impl IntoResponse {
    let credentials = match payload {
        Ok(Json(creds)) => creds,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<()>::ok("Invalid request body", ())),
            )
                .into_response();
        }
    };

    match auth_session.authenticate(credentials).await {
        Ok(Some(user)) => (
            StatusCode::OK,
            Json(ApiResponse::ok("Login successful", Some(user))),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::<()>::ok("Invalid credentials", ())),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::ok(
                "An error occurred during authentication",
                (),
            )),
        )
            .into_response(),
    }
}
pub async fn logout_handler(
    mut auth_session: AuthSession,
) -> impl IntoResponse {
    match auth_session.logout().await {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse::<()>::ok("Logout successful", ())),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::ok("An error occurred during logout", ())),
        )
            .into_response(),
    }
}

pub async fn me(auth_session: AuthSession) -> impl IntoResponse {
    let user = auth_session.user;
    if let Some(user) = user {
        (
            StatusCode::OK,
            Json(ApiResponse::ok(
                "User info retrieved successfully",
                Some(user),
            )),
        )
            .into_response()
    } else {
        (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::<()>::ok("Not authenticated", ())),
        )
            .into_response()
    }
}
