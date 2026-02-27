use crate::domain::user::{CreateUser, User, UserResponse};
use crate::utils::password::password_hashing;
use async_trait::async_trait;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_all(&self) -> Result<Vec<UserResponse>, sqlx::Error>;
    async fn create(&self, user: CreateUser) -> Result<User, sqlx::Error>;
    async fn find_by_id(
        &self,
        id: i32,
    ) -> Result<Option<UserResponse>, sqlx::Error>;
}

pub struct SqliteUserRepository {
    pub pool: sqlx::SqlitePool,
}

#[async_trait]
impl UserRepository for SqliteUserRepository {
    async fn find_all(&self) -> Result<Vec<UserResponse>, sqlx::Error> {
        let users = sqlx::query_as::<_, User>("SELECT * FROM users")
            .fetch_all(&self.pool)
            .await?;

        Ok(users.into_iter().map(UserResponse::from).collect())
    }

    async fn create(&self, user: CreateUser) -> Result<User, sqlx::Error> {
        let hashed_password = password_hashing(&user.password);

        let result = sqlx::query_as::<_, User>(
            "INSERT INTO users (username, email, password, role) VALUES (?, ?, ?, ?) RETURNING id, username, email, password, role, is_active, created_at"
        )
        .bind(user.username)
        .bind(user.email)
        .bind(hashed_password)
        .bind(user.role)
        .fetch_one(&self.pool)
        .await?;

        Ok(result)
    }
    async fn find_by_id(
        &self,
        id: i32,
    ) -> Result<Option<UserResponse>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT id, username, email, password, role, is_active, created_at
            FROM users
            WHERE id = ?
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user.map(UserResponse::from))
    }
}
