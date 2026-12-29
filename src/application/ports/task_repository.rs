use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{error::DomainError, task::Task};

#[async_trait]
pub trait TaskRepository: Send + Sync {
    async fn create(&self, task: &Task) -> Result<(), DomainError>;

    async fn find_all(&self, user_id: Uuid) -> Result<Vec<Task>, DomainError>;

    async fn find_by_id(&self, id: Uuid, user_id: Uuid) -> Result<Option<Task>, DomainError>;

    async fn update(&self, task: &Task) -> Result<(), DomainError>;

    async fn delete(&self, id: Uuid, user_id: Uuid) -> Result<bool, DomainError>;
}
