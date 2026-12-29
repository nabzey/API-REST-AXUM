use super::{auth_handler, openapi::health};
use crate::application::services::auth_service::AuthService;
use axum::{
    Router, middleware,
    routing::{get, post},
};
use std::sync::Arc;
pub fn build_router(auth: Arc<AuthService>) -> Router {
    let protected = Router::new()
        .route("/auth/me", get(auth_handler::me))
        .route_layer(middleware::from_fn_with_state(
            auth.token_service(),
            super::middleware::bearer_auth,
        ));
    Router::new()
        .route("/health", get(health))
        .route("/auth/register", post(auth_handler::register))
        .route("/auth/login", post(auth_handler::login))
        .route("/auth/refresh", post(auth_handler::refresh))
        .route("/auth/logout", post(auth_handler::logout))
        .merge(protected)
        .with_state(auth)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use async_trait::async_trait;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use chrono::{DateTime, Duration, Utc};
    use tower::ServiceExt;
    use uuid::Uuid;

    use crate::{
        application::{
            ports::{
                password_hasher::PasswordHasher, token_repository::TokenRepository,
                token_service::TokenService, user_repository::UserRepository,
            },
            services::auth_service::{AuthConfig, AuthService},
        },
        domain::{error::DomainError, user::User},
    };

    struct EmptyUsers;
    #[async_trait]
    impl UserRepository for EmptyUsers {
        async fn create(&self, _: &User) -> Result<(), DomainError> {
            Ok(())
        }
        async fn find_by_email(&self, _: &str) -> Result<Option<User>, DomainError> {
            Ok(None)
        }
        async fn find_by_id(&self, _: Uuid) -> Result<Option<User>, DomainError> {
            Ok(None)
        }
    }

    struct NoTokens;
    #[async_trait]
    impl TokenRepository for NoTokens {
        async fn save(&self, _: Uuid, _: &str, _: DateTime<Utc>) -> Result<(), DomainError> {
            Ok(())
        }
        async fn consume(&self, _: &str) -> Result<Option<Uuid>, DomainError> {
            Ok(None)
        }
    }

    struct NoPasswords;
    #[async_trait]
    impl PasswordHasher for NoPasswords {
        async fn hash(&self, _: &str) -> Result<String, DomainError> {
            Ok(String::new())
        }
        async fn verify(&self, _: &str, _: &str) -> Result<bool, DomainError> {
            Ok(false)
        }
    }

    struct NoJwt;
    impl TokenService for NoJwt {
        fn create_access_token(&self, _: Uuid, _: Duration) -> Result<String, DomainError> {
            Ok("access".into())
        }
        fn verify_access_token(&self, _: &str) -> Result<Uuid, DomainError> {
            Err(DomainError::InvalidToken)
        }
        fn create_refresh_token(&self) -> String {
            "refresh-token-value-long-enough".into()
        }
        fn hash_refresh_token(&self, token: &str) -> String {
            token.into()
        }
    }

    fn app() -> axum::Router {
        let service = Arc::new(
            AuthService::new(
                Arc::new(EmptyUsers),
                Arc::new(NoTokens),
                Arc::new(NoPasswords),
                Arc::new(NoJwt),
                AuthConfig::default(),
            )
            .unwrap(),
        );
        super::build_router(service)
    }

    #[tokio::test]
    async fn health_route_responds() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn registration_rejects_invalid_email_and_password() {
        let response = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/auth/register")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"email":"bad","password":"short"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn profile_route_requires_bearer_authentication() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/auth/me")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "application/json"
        );
    }
}
