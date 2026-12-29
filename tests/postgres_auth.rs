#![cfg(feature = "auth")]

use std::{str::FromStr, sync::Arc, time::Duration};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use framework_axum::auth::{
    AuthConfig, AuthService, DomainError, LoginAttemptRepository, PasswordHasher, TokenRepository,
    TokenService, UserRepository,
    postgres::{PostgresLoginAttemptRepository, PostgresUserRepository, migrator},
};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use tokio::sync::Barrier;
use uuid::Uuid;

struct BarrierHasher(Arc<Barrier>);

#[async_trait]
impl PasswordHasher for BarrierHasher {
    async fn hash(&self, _: &str) -> Result<String, DomainError> {
        self.0.wait().await;
        Ok("test-hash".into())
    }

    async fn verify(&self, _: &str, _: &str) -> Result<bool, DomainError> {
        Ok(false)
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

struct NoJwt;

impl TokenService for NoJwt {
    fn create_access_token(&self, _: Uuid, _: chrono::Duration) -> Result<String, DomainError> {
        Ok("unused".into())
    }

    fn verify_access_token(&self, _: &str) -> Result<Uuid, DomainError> {
        Err(DomainError::InvalidToken)
    }

    fn create_refresh_token(&self) -> String {
        "unused-refresh-token".into()
    }

    fn hash_refresh_token(&self, value: &str) -> String {
        value.into()
    }
}

async fn with_isolated_schema<T>(test: impl AsyncFnOnce(PgPool) -> T) -> T {
    let url = std::env::var("TEST_DATABASE_URL")
        .expect("définir TEST_DATABASE_URL avec une base dédiée aux tests");
    let admin = PgPool::connect(&url).await.expect("connexion à PostgreSQL");
    let schema = format!("framework_axum_test_{}", Uuid::new_v4().simple());
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .expect("création du schéma isolé");

    let options = PgConnectOptions::from_str(&url)
        .expect("URL PostgreSQL valide")
        .options([("search_path", schema.as_str())]);
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
        .expect("connexion au schéma isolé");
    let result = test(pool.clone()).await;
    pool.close().await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin)
        .await
        .expect("suppression du schéma de test");
    admin.close().await;
    result
}

#[tokio::test]
#[ignore = "requiert TEST_DATABASE_URL vers une base PostgreSQL de test dédiée"]
async fn migrations_concurrent_registration_and_shared_rate_limit_work_in_postgres() {
    with_isolated_schema(async |pool| {
        migrator().run(&pool).await.expect("migrations auth");

        let tables = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = current_schema() AND table_name IN ('framework_axum_users', 'framework_axum_refresh_tokens', 'framework_axum_login_attempts')",
        )
        .fetch_one(&pool)
        .await
        .expect("tables d’auth présentes");
        assert_eq!(tables, 3);

        let users: Arc<dyn UserRepository> = Arc::new(PostgresUserRepository::new(pool.clone()));
        let barrier = Arc::new(Barrier::new(2));
        let service = Arc::new(
            AuthService::new(
                users,
                Arc::new(NoTokens),
                Arc::new(BarrierHasher(barrier)),
                Arc::new(NoJwt),
                AuthConfig::default(),
            )
            .expect("service auth valide"),
        );
        let first = {
            let service = service.clone();
            tokio::spawn(async move {
                service
                    .register("race@example.com".into(), "password-long-enough".into())
                    .await
            })
        };
        let second = {
            let service = service.clone();
            tokio::spawn(async move {
                service
                    .register("race@example.com".into(), "password-long-enough".into())
                    .await
            })
        };
        let results = [first.await.unwrap(), second.await.unwrap()];
        assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
        assert_eq!(
            results
                .iter()
                .filter(|result| matches!(result, Err(DomainError::EmailAlreadyUsed)))
                .count(),
            1
        );

        let limiter_a: Arc<dyn LoginAttemptRepository> =
            Arc::new(PostgresLoginAttemptRepository::new(pool.clone()));
        let limiter_b: Arc<dyn LoginAttemptRepository> =
            Arc::new(PostgresLoginAttemptRepository::new(pool.clone()));
        let mut tasks = Vec::new();
        for index in 0..12 {
            let limiter = if index % 2 == 0 { limiter_a.clone() } else { limiter_b.clone() };
            tasks.push(tokio::spawn(async move {
                limiter
                    .take_attempt("shared@example.com", 5, Duration::from_secs(60))
                    .await
                    .unwrap()
            }));
        }
        let mut allowed = 0;
        for task in tasks {
            allowed += usize::from(task.await.unwrap());
        }
        assert_eq!(allowed, 5);
    })
    .await;
}
