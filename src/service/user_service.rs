use crate::domain::user::{User, CreateUser};
use crate::error::AppError;
use crate::repository::user_repository::UserRepository;
use std::sync::Arc;

pub struct UserService {
    user_repo: Arc<UserRepository>,
}

impl UserService {
    pub fn new(user_repo: Arc<UserRepository>) -> Self {
        Self { user_repo }
    }

    pub async fn get_all_users(&self) -> Result<Vec<User>, AppError> {
        self.user_repo.get_all().await
    }

    pub async fn get_user_by_id(&self, id: i32) -> Result<User, AppError> {
        self.user_repo.get_by_id(id).await
    }

    pub async fn create_user(&self, new_user: CreateUser) -> Result<User, AppError> {
        // Here you could add business logic, like checking if the user already exists
        self.user_repo.create(new_user).await
    }
}
