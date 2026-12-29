use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::ports::task_repository::TaskRepository,
    domain::{error::DomainError, task::Task},
};

pub struct PostgresTaskRepository {
    pool: PgPool,
}
impl PostgresTaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}
type TaskRow = (
    Uuid,
    Uuid,
    String,
    Option<String>,
    bool,
    chrono::DateTime<chrono::Utc>,
    chrono::DateTime<chrono::Utc>,
);
fn task((id, user_id, title, description, done, created_at, updated_at): TaskRow) -> Task {
    Task {
        id,
        user_id,
        title,
        description,
        done,
        created_at,
        updated_at,
    }
}

#[async_trait]
impl TaskRepository for PostgresTaskRepository {
    async fn create(&self, t: &Task) -> Result<(), DomainError> {
        sqlx::query("INSERT INTO tasks (id,user_id,title,description,done,created_at,updated_at) VALUES ($1,$2,$3,$4,$5,$6,$7)")
            .bind(t.id).bind(t.user_id).bind(&t.title).bind(&t.description).bind(t.done).bind(t.created_at).bind(t.updated_at).execute(&self.pool).await.map_err(internal)?;
        Ok(())
    }
    async fn find_all(&self, user_id: Uuid) -> Result<Vec<Task>, DomainError> {
        let rows = sqlx::query_as::<_,TaskRow>("SELECT id,user_id,title,description,done,created_at,updated_at FROM tasks WHERE user_id=$1 ORDER BY created_at DESC")
            .bind(user_id).fetch_all(&self.pool).await.map_err(internal)?;
        Ok(rows.into_iter().map(task).collect())
    }
    async fn find_by_id(&self, id: Uuid, user_id: Uuid) -> Result<Option<Task>, DomainError> {
        let row=sqlx::query_as::<_,TaskRow>("SELECT id,user_id,title,description,done,created_at,updated_at FROM tasks WHERE id=$1 AND user_id=$2").bind(id).bind(user_id).fetch_optional(&self.pool).await.map_err(internal)?;
        Ok(row.map(task))
    }
    async fn update(&self, t: &Task) -> Result<(), DomainError> {
        sqlx::query("UPDATE tasks SET title=$1,description=$2,done=$3,updated_at=$4 WHERE id=$5 AND user_id=$6").bind(&t.title).bind(&t.description).bind(t.done).bind(t.updated_at).bind(t.id).bind(t.user_id).execute(&self.pool).await.map_err(internal)?;
        Ok(())
    }
    async fn delete(&self, id: Uuid, user_id: Uuid) -> Result<bool, DomainError> {
        let r = sqlx::query("DELETE FROM tasks WHERE id=$1 AND user_id=$2")
            .bind(id)
            .bind(user_id)
            .execute(&self.pool)
            .await
            .map_err(internal)?;
        Ok(r.rows_affected() > 0)
    }
}
fn internal(e: sqlx::Error) -> DomainError {
    DomainError::Internal(e.to_string())
}
