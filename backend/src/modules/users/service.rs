use mongodb::bson::oid::ObjectId;

use crate::common::errors::{AppError, AppResult};

use super::{dto::UserResponse, repository::UserRepository};

#[derive(Clone)]
pub struct UserService {
    repo: UserRepository,
}

impl UserService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            repo: UserRepository::new(db),
        }
    }

    pub fn repository(&self) -> &UserRepository {
        &self.repo
    }

    pub async fn get_response_by_id(&self, id: ObjectId) -> AppResult<UserResponse> {
        let user = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;
        Ok(UserResponse::from(&user))
    }
}
