use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use super::{auth_handler, dto};

struct BearerSecurity;

impl Modify for BearerSecurity {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        openapi
            .components
            .get_or_insert_with(utoipa::openapi::Components::new)
            .add_security_scheme(
                "BearerAuth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .description(Some("JWT reçu depuis /auth/login"))
                        .build(),
                ),
            );
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        health,
        auth_handler::register,
        auth_handler::login,
        auth_handler::refresh,
        auth_handler::logout,
        auth_handler::me
    ),
    components(
        schemas(
            dto::RegisterRequest,
            dto::LoginRequest,
            dto::RefreshRequest,
            dto::TokenResponse,
            dto::UserResponse
        )
    ),
    modifiers(&BearerSecurity),
    tags(
        (name = "Santé", description = "État de l’API"),
        (name = "Authentification", description = "Inscription et gestion des tokens")
    ),
    info(
        title = "API d’authentification",
        version = "0.1.0",
        description = "API REST Axum avec authentification JWT."
    )
)]
pub struct ApiDoc;

#[utoipa::path(
    get,
    path = "/health",
    tag = "Santé",
    responses((status = 200, description = "API disponible", body = String))
)]
pub async fn health() -> &'static str {
    "ok"
}
