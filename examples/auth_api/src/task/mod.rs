mod model;

use std::sync::Arc;

use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    middleware,
    routing::{get, post},
};
use chrono::{DateTime, Utc};
use framework_axum::auth::{DomainError, TokenService, http::bearer_auth};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use model::Task;

#[derive(Deserialize, Validate, utoipa::ToSchema)]
struct CreateTask {
    #[validate(length(min = 1, max = 200))]
    title: String,
    #[validate(length(max = 5000))]
    description: Option<String>,
}

#[derive(Deserialize, Validate, utoipa::ToSchema)]
struct UpdateTask {
    #[validate(length(min = 1, max = 200))]
    title: String,
    #[validate(length(max = 5000))]
    description: Option<String>,
    done: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
struct TaskView {
    id: Uuid,
    title: String,
    description: Option<String>,
    done: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<Task> for TaskView {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            title: task.title,
            description: task.description,
            done: task.done,
            created_at: task.created_at,
            updated_at: task.updated_at,
        }
    }
}

type TaskRow = (
    Uuid,
    Uuid,
    String,
    Option<String>,
    bool,
    DateTime<Utc>,
    DateTime<Utc>,
);
fn from_row((id, user_id, title, description, done, created_at, updated_at): TaskRow) -> Task {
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

pub fn routes(pool: PgPool, tokens: Arc<dyn TokenService>) -> Router {
    Router::new()
        .route("/tasks", post(create).get(list))
        .route("/tasks/{id}", get(get_one).put(update).delete(delete_one))
        .route_layer(middleware::from_fn_with_state(tokens, bearer_auth))
        .with_state(pool)
}

#[utoipa::path(post, path="/tasks", tag="Tâches", security(("BearerAuth"=[])), request_body=CreateTask, responses((status=201, body=TaskView)))]
async fn create(
    State(pool): State<PgPool>,
    Extension(user_id): Extension<Uuid>,
    Json(body): Json<CreateTask>,
) -> Result<(axum::http::StatusCode, Json<TaskView>), DomainError> {
    body.validate()
        .map_err(|e| DomainError::Validation(e.to_string()))?;
    let task = Task::new(user_id, body.title, body.description);
    sqlx::query("INSERT INTO framework_axum_example_tasks (id,user_id,title,description,done,created_at,updated_at) VALUES ($1,$2,$3,$4,$5,$6,$7)")
        .bind(task.id).bind(task.user_id).bind(&task.title).bind(&task.description).bind(task.done).bind(task.created_at).bind(task.updated_at)
        .execute(&pool).await.map_err(internal)?;
    Ok((axum::http::StatusCode::CREATED, Json(task.into())))
}

#[utoipa::path(get, path="/tasks", tag="Tâches", security(("BearerAuth"=[])), responses((status=200, body=[TaskView])))]
async fn list(
    State(pool): State<PgPool>,
    Extension(user_id): Extension<Uuid>,
) -> Result<Json<Vec<TaskView>>, DomainError> {
    let rows = sqlx::query_as::<_, TaskRow>("SELECT id,user_id,title,description,done,created_at,updated_at FROM framework_axum_example_tasks WHERE user_id=$1 ORDER BY created_at DESC")
        .bind(user_id).fetch_all(&pool).await.map_err(internal)?;
    Ok(Json(
        rows.into_iter().map(from_row).map(Into::into).collect(),
    ))
}

#[utoipa::path(get, path="/tasks/{id}", tag="Tâches", security(("BearerAuth"=[])), params(("id"=Uuid,Path)), responses((status=200, body=TaskView),(status=404, description="Tâche introuvable")))]
async fn get_one(
    State(pool): State<PgPool>,
    Extension(user_id): Extension<Uuid>,
    Path(id): Path<Uuid>,
) -> Result<Json<TaskView>, DomainError> {
    let row = sqlx::query_as::<_, TaskRow>("SELECT id,user_id,title,description,done,created_at,updated_at FROM framework_axum_example_tasks WHERE id=$1 AND user_id=$2")
        .bind(id).bind(user_id).fetch_optional(&pool).await.map_err(internal)?.ok_or(DomainError::NotFound)?;
    Ok(Json(from_row(row).into()))
}

#[utoipa::path(put, path="/tasks/{id}", tag="Tâches", security(("BearerAuth"=[])), params(("id"=Uuid,Path)), request_body=UpdateTask, responses((status=200, body=TaskView),(status=404, description="Tâche introuvable")))]
async fn update(
    State(pool): State<PgPool>,
    Extension(user_id): Extension<Uuid>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateTask>,
) -> Result<Json<TaskView>, DomainError> {
    body.validate()
        .map_err(|e| DomainError::Validation(e.to_string()))?;
    let row = sqlx::query_as::<_, TaskRow>("UPDATE framework_axum_example_tasks SET title=$1,description=$2,done=$3,updated_at=NOW() WHERE id=$4 AND user_id=$5 RETURNING id,user_id,title,description,done,created_at,updated_at")
        .bind(body.title).bind(body.description).bind(body.done).bind(id).bind(user_id).fetch_optional(&pool).await.map_err(internal)?.ok_or(DomainError::NotFound)?;
    Ok(Json(from_row(row).into()))
}

#[utoipa::path(delete, path="/tasks/{id}", tag="Tâches", security(("BearerAuth"=[])), params(("id"=Uuid,Path)), responses((status=204, description="Tâche supprimée"),(status=404, description="Tâche introuvable")))]
async fn delete_one(
    State(pool): State<PgPool>,
    Extension(user_id): Extension<Uuid>,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, DomainError> {
    let result = sqlx::query("DELETE FROM framework_axum_example_tasks WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user_id)
        .execute(&pool)
        .await
        .map_err(internal)?;
    if result.rows_affected() == 0 {
        return Err(DomainError::NotFound);
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}

fn internal(error: sqlx::Error) -> DomainError {
    DomainError::Internal(error.to_string())
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(create,list,get_one,update,delete_one), components(schemas(CreateTask,UpdateTask,TaskView)), tags((name="Tâches",description="CRUD de démonstration")))]
pub struct TaskApiDoc;
