use crate::domain::user::User;
use async_trait::async_trait;

use create::domain::{error::DomainError, user::User};
use std::option::Option;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, task: Task) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: Uuid, user_id: Uuid) -> Result<Option<Task>, DomainError>;
    async fn find_all(&self, user_id: Uuid) -> Result<Vec<Task>, DomainError>;
    async fn update(&self, task: Task, user_id: Uuid) -> Result<(), DomainError>;
    async fn delete(&self, id: Uuid, user_id: Uuid) -> Result<(), DomainError>;
}
