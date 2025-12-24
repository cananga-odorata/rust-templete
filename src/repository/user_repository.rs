use crate::db::connection::DbPool;
use crate::domain::user::{User, CreateUser};
use crate::error::AppError;

pub struct UserRepository {
    pool: DbPool,
}

impl UserRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> Result<Vec<User>, AppError> {
        let users = sqlx::query_as!(User, "SELECT id, username, email FROM users")
            .fetch_all(&self.pool)
            .await?;
        Ok(users)
    }

    pub async fn get_by_id(&self, id: i32) -> Result<User, AppError> {
        let user = sqlx::query_as!(User, "SELECT id, username, email FROM users WHERE id = $1", id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(user)
    }

    pub async fn create(&self, new_user: CreateUser) -> Result<User, AppError> {
        let user = sqlx::query_as!(
            User,
            "INSERT INTO users (username, email) VALUES ($1, $2) RETURNING id, username, email",
            new_user.username,
            new_user.email
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(user)
    }
}
