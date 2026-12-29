use crate::domain::error::DomainError;
use crate::infrastructure::http::{dto::*, router::AppState};
use axum::{
    Extension, Json,
    extract::{Path, State},
};
use uuid::Uuid;
use validator::Validate;
#[utoipa::path(
    post,
    path = "/tasks",
    tag = "Tâches",
    security(("BearerAuth" = [])),
    request_body = CreateTaskRequest,
    responses(
        (status = 201, description = "Tâche créée", body = TaskResponse),
        (status = 401, description = "JWT absent ou invalide"),
        (status = 422, description = "Données invalides")
    )
)]
pub async fn create(
    State(s): State<AppState>,
    Extension(uid): Extension<Uuid>,
    Json(b): Json<CreateTaskRequest>,
) -> Result<(axum::http::StatusCode, Json<TaskResponse>), DomainError> {
    b.validate()
        .map_err(|e| DomainError::Validation(e.to_string()))?;
    let t = s.tasks.create(uid, b.title, b.description).await?;
    Ok((axum::http::StatusCode::CREATED, Json(t.into())))
}
#[utoipa::path(
    get,
    path = "/tasks",
    tag = "Tâches",
    security(("BearerAuth" = [])),
    responses(
        (status = 200, description = "Liste des tâches", body = [TaskResponse]),
        (status = 401, description = "JWT absent ou invalide")
    )
)]
pub async fn list(
    State(s): State<AppState>,
    Extension(uid): Extension<Uuid>,
) -> Result<Json<Vec<TaskResponse>>, DomainError> {
    Ok(Json(
        s.tasks
            .list(uid)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}
#[utoipa::path(
    get,
    path = "/tasks/{id}",
    tag = "Tâches",
    security(("BearerAuth" = [])),
    params(("id" = Uuid, Path, description = "Identifiant de la tâche")),
    responses(
        (status = 200, description = "Tâche trouvée", body = TaskResponse),
        (status = 401, description = "JWT absent ou invalide"),
        (status = 404, description = "Tâche introuvable")
    )
)]
pub async fn get(
    State(s): State<AppState>,
    Extension(uid): Extension<Uuid>,
    Path(id): Path<Uuid>,
) -> Result<Json<TaskResponse>, DomainError> {
    Ok(Json(s.tasks.get(id, uid).await?.into()))
}
#[utoipa::path(
    put,
    path = "/tasks/{id}",
    tag = "Tâches",
    security(("BearerAuth" = [])),
    params(("id" = Uuid, Path, description = "Identifiant de la tâche")),
    request_body = UpdateTaskRequest,
    responses(
        (status = 200, description = "Tâche mise à jour", body = TaskResponse),
        (status = 401, description = "JWT absent ou invalide"),
        (status = 404, description = "Tâche introuvable"),
        (status = 422, description = "Données invalides")
    )
)]
pub async fn update(
    State(s): State<AppState>,
    Extension(uid): Extension<Uuid>,
    Path(id): Path<Uuid>,
    Json(b): Json<UpdateTaskRequest>,
) -> Result<Json<TaskResponse>, DomainError> {
    b.validate()
        .map_err(|e| DomainError::Validation(e.to_string()))?;
    Ok(Json(
        s.tasks
            .update(id, uid, b.title, b.description, b.done)
            .await?
            .into(),
    ))
}
#[utoipa::path(
    delete,
    path = "/tasks/{id}",
    tag = "Tâches",
    security(("BearerAuth" = [])),
    params(("id" = Uuid, Path, description = "Identifiant de la tâche")),
    responses(
        (status = 204, description = "Tâche supprimée"),
        (status = 401, description = "JWT absent ou invalide"),
        (status = 404, description = "Tâche introuvable")
    )
)]
pub async fn delete(
    State(s): State<AppState>,
    Extension(uid): Extension<Uuid>,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, DomainError> {
    s.tasks.delete(id, uid).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
