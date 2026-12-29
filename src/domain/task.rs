use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub done: bool,
    pub user_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Task {
    pub fn new(title: String, description: String, user_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            title,
            description,
            done: false,
            user_id,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    pub fn update(&mut self, title: String, description: Option<String>, done: bool) {
        self.done = done;
        self.description = description;
        self.title = title;
        self.updated_at = Utc::now();
    }

    pub fn uncomplete(&mut self) {
        self.completed = false;
    }
}
