use crate::domain::error::DomainError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
impl IntoResponse for DomainError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            DomainError::EmailAlreadyUsed => (StatusCode::CONFLICT, "Cet email est déjà utilisé"),
            DomainError::InvalidCredentials => {
                (StatusCode::UNAUTHORIZED, "Email ou mot de passe incorrect")
            }
            DomainError::TooManyAttempts => (
                StatusCode::TOO_MANY_REQUESTS,
                "Trop de tentatives de connexion",
            ),
            DomainError::InvalidToken => (StatusCode::UNAUTHORIZED, "Token invalide ou expiré"),
            DomainError::NotFound => (StatusCode::NOT_FOUND, "Ressource introuvable"),
            DomainError::Validation(ref e) => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({"error":"Données invalides","details":e})),
                )
                    .into_response();
            }
            DomainError::Internal(ref e) => {
                tracing::error!(error=%e,"erreur interne");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne")
            }
        };
        (status, Json(json!({"error":message}))).into_response()
    }
}
