use crate::domain::user::{CreateUser, User, UserResponse};
use crate::utils::password::password_hashing;
use async_trait::async_trait;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_all(
        &self,
        page: i64,
        per_page: i64,
        search: Option<String>,
    ) -> Result<Vec<UserResponse>, sqlx::Error>;
    async fn count_all(
        &self,
        search: Option<String>,
    ) -> Result<i64, sqlx::Error>;
    async fn create(
        &self,
        user: CreateUser,
    ) -> Result<UserResponse, sqlx::Error>;
    async fn find_by_id(
        &self,
        id: i32,
    ) -> Result<Option<UserResponse>, sqlx::Error>;
    async fn find_by_email(
        &self,
        email: &str,
    ) -> Result<Option<UserResponse>, sqlx::Error>;
    async fn find_by_username(
        &self,
        username: &str,
    ) -> Result<Option<UserResponse>, sqlx::Error>;

    async fn find_user_credential(
        &self,
        email: &str,
    ) -> Result<Option<User>, sqlx::Error>;
}

pub struct SqliteUserRepository {
    pub pool: sqlx::SqlitePool,
}

#[async_trait]
impl UserRepository for SqliteUserRepository {
    async fn find_all(
        &self,
        page: i64,
        per_page: i64,
        search: Option<String>,
    ) -> Result<Vec<UserResponse>, sqlx::Error> {
        let offset = (page - 1) * per_page;
        let query = if let Some(search) = search {
            sqlx::query_as::<_, User>("SELECT * FROM users WHERE username LIKE ? OR email LIKE ? LIMIT ? OFFSET ?")
                .bind(format!("%{}%", search))
                .bind(format!("%{}%", search))
                .bind(per_page)
                .bind(offset)
        } else {
            sqlx::query_as::<_, User>("SELECT * FROM users LIMIT ? OFFSET ?")
                .bind(per_page)
                .bind(offset)
        };

        let users = query.fetch_all(&self.pool).await?;

        Ok(users.into_iter().map(UserResponse::from).collect())
    }

    async fn count_all(
        &self,
        search: Option<String>,
    ) -> Result<i64, sqlx::Error> {
        let query = if let Some(search) = search {
            sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM users WHERE username LIKE ? OR email LIKE ?")
                .bind(format!("%{}%", search))
                .bind(format!("%{}%", search))
        } else {
            sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM users")
        };

        let result = query.fetch_one(&self.pool).await?;

        Ok(result.0)
    }

    async fn create(
        &self,
        user: CreateUser,
    ) -> Result<UserResponse, sqlx::Error> {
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

        Ok(UserResponse::from(result))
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

    async fn find_by_email(
        &self,
        email: &str,
    ) -> Result<Option<UserResponse>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT id, username, email, password, role, is_active, created_at
            FROM users
            WHERE email = ?
            "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user.map(UserResponse::from))
    }

    async fn find_by_username(
        &self,
        username: &str,
    ) -> Result<Option<UserResponse>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT id, username, email, password, role, is_active, created_at
            FROM users
            WHERE username = ?
            "#,
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user.map(UserResponse::from))
    }

    async fn find_user_credential(
        &self,
        email: &str,
    ) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT id, username, email, password, role, is_active, created_at
            FROM users
            WHERE email = ? OR username = ?
            "#,
        )
        .bind(email)
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }
}
