use crate::application::services::auth_service::AuthService;
use crate::infrastructure::http::dto::*;
use axum::{Extension, Json, extract::State};
use std::sync::Arc;
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    post,
    path = "/auth/register",
    tag = "Authentification",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "Compte créé", body = UserResponse),
        (status = 409, description = "Adresse email déjà utilisée"),
        (status = 422, description = "Données invalides")
    )
)]
pub async fn register(
    State(s): State<Arc<AuthService>>,
    Json(b): Json<RegisterRequest>,
) -> Result<(axum::http::StatusCode, Json<UserResponse>), crate::domain::error::DomainError> {
    b.validate()
        .map_err(|e| crate::domain::error::DomainError::Validation(e.to_string()))?;
    let u = s.register(b.email, b.password).await?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(UserResponse::from(&u)),
    ))
}
#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "Authentification",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Tokens créés", body = TokenResponse),
        (status = 401, description = "Identifiants invalides"),
        (status = 422, description = "Données invalides"),
        (status = 429, description = "Trop de tentatives")
    )
)]
pub async fn login(
    State(s): State<Arc<AuthService>>,
    Json(b): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, crate::domain::error::DomainError> {
    b.validate()
        .map_err(|e| crate::domain::error::DomainError::Validation(e.to_string()))?;
    let t = s.login(b.email, b.password).await?;
    Ok(Json(TokenResponse {
        access_token: t.access_token,
        refresh_token: t.refresh_token,
        token_type: "Bearer",
    }))
}
#[utoipa::path(
    post,
    path = "/auth/refresh",
    tag = "Authentification",
    request_body = RefreshRequest,
    responses(
        (status = 200, description = "Tokens renouvelés", body = TokenResponse),
        (status = 401, description = "Refresh token invalide ou expiré")
    )
)]
pub async fn refresh(
    State(s): State<Arc<AuthService>>,
    Json(b): Json<RefreshRequest>,
) -> Result<Json<TokenResponse>, crate::domain::error::DomainError> {
    b.validate()
        .map_err(|e| crate::domain::error::DomainError::Validation(e.to_string()))?;
    let t = s.refresh(&b.refresh_token).await?;
    Ok(Json(TokenResponse {
        access_token: t.access_token,
        refresh_token: t.refresh_token,
        token_type: "Bearer",
    }))
}
#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = "Authentification",
    request_body = RefreshRequest,
    responses((status = 204, description = "Refresh token révoqué"))
)]
pub async fn logout(
    State(s): State<Arc<AuthService>>,
    Json(b): Json<RefreshRequest>,
) -> Result<axum::http::StatusCode, crate::domain::error::DomainError> {
    b.validate()
        .map_err(|e| crate::domain::error::DomainError::Validation(e.to_string()))?;
    s.logout(&b.refresh_token).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
#[utoipa::path(
    get,
    path = "/auth/me",
    tag = "Authentification",
    security(("BearerAuth" = [])),
    responses(
        (status = 200, description = "Profil courant", body = UserResponse),
        (status = 401, description = "JWT absent ou invalide")
    )
)]
pub async fn me(
    State(s): State<Arc<AuthService>>,
    Extension(id): Extension<Uuid>,
) -> Result<Json<UserResponse>, crate::domain::error::DomainError> {
    let u = s.get_user(id).await?;
    Ok(Json(UserResponse::from(&u)))
}
