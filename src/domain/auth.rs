use std::sync::Arc;

use crate::{
    domain::user::UserResponse as User, repository::user_repo::UserRepository,
    utils::password::password_verification,
};

use axum_login::{AuthUser, AuthnBackend};

impl AuthUser for User {
    type Id = i32;

    fn id(&self) -> Self::Id {
        self.id
    }

    fn session_auth_hash(&self) -> &[u8] {
        &[]
    }
}

#[derive(Clone)]
pub struct Backend {
    pub user_repo: Arc<dyn UserRepository>,
}

use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize, Validate, Debug)]
pub struct Credentials {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8, max = 30))]
    pub password: String,
}

impl AuthnBackend for Backend {
    type User = User;
    type Credentials = Credentials;
    type Error = std::convert::Infallible;

    async fn authenticate(
        &self,
        credentials: Self::Credentials,
    ) -> Result<Option<Self::User>, Self::Error> {
        if let Ok(Some(user)) = self
            .user_repo
            .find_user_credential(&credentials.email)
            .await
        {
            if password_verification(&credentials.password, &user.password) {
                return Ok(Some(User {
                    id: user.id,
                    username: user.username,
                    email: user.email,
                    role: user.role,
                    is_active: user.is_active,
                    created_at: user.created_at,
                }));
            }
        }
        Ok(None)
    }

    async fn get_user(
        &self,
        user_id: &axum_login::UserId<Self>,
    ) -> Result<Option<Self::User>, Self::Error> {
        if let Ok(Some(user)) = self.user_repo.find_by_id(*user_id).await {
            return Ok(Some(User {
                id: user.id,
                username: user.username,
                email: user.email,
                role: user.role,
                is_active: user.is_active,
                created_at: user.created_at,
            }));
        }
        Ok(None)
    }
}

pub type AuthSession = axum_login::AuthSession<Backend>;
