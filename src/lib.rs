use std::sync::Arc;

pub mod domain;
pub mod handlers;
pub mod repository;
pub mod routes;
pub mod utils;

pub struct AppState {
    pub user_repo: Arc<dyn repository::user_repo::UserRepository>,
}
