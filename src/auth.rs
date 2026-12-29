//! API d’authentification de référence, activée avec la feature `auth`.

pub use crate::application::ports::{
    login_attempt_repository::LoginAttemptRepository, password_hasher::PasswordHasher,
    token_repository::TokenRepository, token_service::TokenService,
    user_repository::UserRepository,
};
pub use crate::application::services::auth_service::{AuthConfig, AuthService, TokenPair};
pub use crate::config::Config;
pub use crate::domain::{error::DomainError, user::User};
pub use chrono::Duration;

pub mod http {
    pub use crate::infrastructure::http::{
        dto::{LoginRequest, RefreshRequest, RegisterRequest, TokenResponse, UserResponse},
        middleware::bearer_auth,
        openapi::ApiDoc,
        router::build_router,
    };
}

pub mod postgres {
    pub use crate::infrastructure::persistence::{
        migrator, postgres_login_attempt_repository::PostgresLoginAttemptRepository,
        postgres_token_repository::PostgresTokenRepository,
        postgres_user_repository::PostgresUserRepository,
    };
}

pub mod security {
    pub use crate::infrastructure::security::{
        argon2_hasher::Argon2Hasher, jwt_service::JwtService,
    };
}
