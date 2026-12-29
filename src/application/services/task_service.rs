use std::sync::Arc;

use uuid::Uuid;

use crate::application::ports::task_repository::TaskRepository;
use crate::domain::{error::DomainError, task::Task};

pub struct TaskService {
    pub tasks: Arc<dyn TaskRepository>,
}

impl TaskService {
    pub async fn create(
        &self,
        user_id: Uuid,
        title: String,
        description: Option<String>,
    ) -> Result<Task, DomainError> {
        let task = Task::new(user_id, title, description);
        self.tasks.create(&task).await?;
        Ok(task)
    }

    pub async fn list(&self, user_id: Uuid) -> Result<Vec<Task>, DomainError> {
        self.tasks.find_all(user_id).await
    }

    pub async fn get(&self, id: Uuid, user_id: Uuid) -> Result<Task, DomainError> {
        self.tasks
            .find_by_id(id, user_id)
            .await?
            .ok_or(DomainError::NotFound)
    }

    pub async fn update(
        &self,
        id: Uuid,
        user_id: Uuid,
        title: String,
        description: Option<String>,
        done: bool,
    ) -> Result<Task, DomainError> {
        let mut task = self.get(id, user_id).await?; // mut = modifiable
        task.update(title, description, done);
        self.tasks.update(&task).await?;
        Ok(task)
    }

    pub async fn delete(&self, id: Uuid, user_id: Uuid) -> Result<(), DomainError> {
        if self.tasks.delete(id, user_id).await? {
            Ok(())
        } else {
            Err(DomainError::NotFound)
        }
    }
}
