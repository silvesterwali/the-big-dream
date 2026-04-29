use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};

use serde_json::{Value, json};
use tower::ServiceExt;

mod common;

#[tokio::test]
async fn it_can_login() {
    let state = common::setup_test_app().await;

    // Seed a user so there is something to authenticate against.
    // The repository hashes the password with Argon2 on create.
    state
        .user_repo
        .create(the_big_dream::domain::user::CreateUser {
            username: "silvesterwali".to_string(),
            email: "silvesterwali@gmail.com".to_string(),
            password: "password1234".to_string(),
            role: "user".to_string(),
        })
        .await
        .expect("Failed to seed test user");

    let app = the_big_dream::routes::create_routes(state);

    // The handler extracts `Json<Credentials>`, so we must send
    // application/json data with the `email` field
    // (matching the Credentials struct).
    let json_body = json!({
        "email": "silvesterwali@gmail.com",
        "password": "password1234"
    });

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/login")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(json_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();

    // Print the response body for debugging in case the assertion fails.
    eprintln!("Login response ({status}): {json}");

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["message"], "Login successful");
    assert!(json["data"].is_object(), "Expected user data in response");
    assert!(json["data"]["id"].is_number());
    assert_eq!(json["data"]["username"], "silvesterwali");
    assert_eq!(json["data"]["email"], "silvesterwali@gmail.com");
    // The password field should NOT be present in UserResponse
    assert!(json["data"].get("password").is_none());
}

#[tokio::test]
async fn it_cannot_login_with_wrong_password() {
    let state = common::setup_test_app().await;

    state
        .user_repo
        .create(the_big_dream::domain::user::CreateUser {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "correct_password".to_string(),
            role: "user".to_string(),
        })
        .await
        .expect("Failed to seed test user");

    let app = the_big_dream::routes::create_routes(state);

    let json_body = json!({
        "email": "test@example.com",
        "password": "wrong_password1"
    });

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/login")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(json_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn it_cannot_login_with_nonexistent_user() {
    let state = common::setup_test_app().await;
    let app = the_big_dream::routes::create_routes(state);

    let json_body = json!({
        "email": "nobody@example.com",
        "password": "doesntmatter1"
    });

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/login")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(json_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn it_returns_bad_request_for_invalid_body() {
    let state = common::setup_test_app().await;
    let app = the_big_dream::routes::create_routes(state);

    // Send malformed JSON (missing required fields)
    let json_body = json!({
        "foo": "bar"
    });

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/login")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(json_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
