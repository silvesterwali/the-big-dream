use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use tower::ServiceExt;

mod common;

#[tokio::test]
async fn it_can_create_user() {
    // Setup
    let state = common::setup_test_app().await;
    let app = the_big_dream::routes::create_routes(state);

    // Make request
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/users")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "username": "testuser",
                        "email": "test@example.com",
                        "password": "password123",
                        "role": "user"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    // Assert
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn it_can_get_all_users() {
    // Setup
    let state = common::setup_test_app().await;

    // Create a test user first
    state
        .user_repo
        .create(the_big_dream::domain::user::CreateUser {
            username: "johndoe".to_string(),
            email: "john@example.com".to_string(),
            password: "password123".to_string(),
            role: "user".to_string(),
        })
        .await
        .unwrap();

    let app = the_big_dream::routes::create_routes(state);

    // Make request
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/users")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let response_status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(response_status, StatusCode::OK);
    assert!(json.is_object());
    let users = json.as_object().unwrap();
    for (_key, user) in users["data"].as_array().unwrap().iter().enumerate() {
        assert!(user.get("id").is_some());
        assert!(user.get("username").is_some());
        assert!(user.get("email").is_some());
        assert!(user.get("role").is_some());
        assert!(user.get("is_active").is_some());
        assert!(user.get("created_at").is_some());
    }
    // assert pagination
    let meta = json.get("meta").unwrap();
    assert_eq!(meta.get("total").unwrap().as_i64().unwrap(), 1);
    assert_eq!(meta.get("page").unwrap().as_i64().unwrap(), 1);
    assert_eq!(meta.get("per_page").unwrap().as_i64().unwrap(), 25);
}

#[tokio::test]
async fn it_can_get_user_by_id() {
    // Setup
    let state = common::setup_test_app().await;

    // Create a test user first
    let user = state
        .user_repo
        .create(the_big_dream::domain::user::CreateUser {
            username: "alice".to_string(),
            email: "alice@example.com".to_string(),
            password: "password123".to_string(),
            role: "admin".to_string(),
        })
        .await
        .unwrap();

    let app = the_big_dream::routes::create_routes(state);

    // Make request
    let response = app
        .oneshot(
            Request::builder()
                .uri(&format!("/api/users/{}", user.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn it_cannot_return_not_found_for_non_existent_user() {
    // Setup
    let state = common::setup_test_app().await;
    let app = the_big_dream::routes::create_routes(state);

    // Make request with non-existent ID
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/users/99999")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
