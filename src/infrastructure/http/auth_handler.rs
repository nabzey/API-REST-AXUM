use crate::infrastructure::http::{dto::*, router::AppState};
use axum::{Extension, Json, extract::State};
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
    State(s): State<AppState>,
    Json(b): Json<RegisterRequest>,
) -> Result<(axum::http::StatusCode, Json<UserResponse>), crate::domain::error::DomainError> {
    b.validate()
        .map_err(|e| crate::domain::error::DomainError::Validation(e.to_string()))?;
    let u = s.auth.register(b.email, b.password).await?;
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
        (status = 401, description = "Identifiants invalides")
    )
)]
pub async fn login(
    State(s): State<AppState>,
    Json(b): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, crate::domain::error::DomainError> {
    let t = s.auth.login(b.email, b.password).await?;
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
    State(s): State<AppState>,
    Json(b): Json<RefreshRequest>,
) -> Result<Json<TokenResponse>, crate::domain::error::DomainError> {
    let t = s.auth.refresh(&b.refresh_token).await?;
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
    State(s): State<AppState>,
    Json(b): Json<RefreshRequest>,
) -> Result<axum::http::StatusCode, crate::domain::error::DomainError> {
    s.auth.logout(&b.refresh_token).await?;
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
    State(s): State<AppState>,
    Extension(id): Extension<Uuid>,
) -> Result<Json<UserResponse>, crate::domain::error::DomainError> {
    let u = s
        .auth
        .users
        .find_by_id(id)
        .await?
        .ok_or(crate::domain::error::DomainError::NotFound)?;
    Ok(Json(UserResponse::from(&u)))
}
