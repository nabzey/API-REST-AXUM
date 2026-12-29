use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::{
    application::ports::login_attempt_repository::LoginAttemptRepository,
    domain::error::DomainError,
};

/// Limiteur partageable entre plusieurs processus via PostgreSQL.
pub struct PostgresLoginAttemptRepository {
    pool: PgPool,
    cleanup_counter: AtomicU64,
}

impl PostgresLoginAttemptRepository {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            cleanup_counter: AtomicU64::new(0),
        }
    }

    fn email_key(email: &str) -> String {
        Sha256::digest(email.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

#[async_trait]
impl LoginAttemptRepository for PostgresLoginAttemptRepository {
    async fn take_attempt(
        &self,
        email: &str,
        max_attempts: u32,
        window: Duration,
    ) -> Result<bool, DomainError> {
        let max_attempts = i32::try_from(max_attempts)
            .map_err(|_| DomainError::Validation("LOGIN_MAX_ATTEMPTS est trop grand".into()))?;
        let allowed = sqlx::query_scalar::<_, bool>(
            "INSERT INTO framework_axum_login_attempts (email_hash, attempts, window_started_at) VALUES ($1, 1, NOW()) \
             ON CONFLICT (email_hash) DO UPDATE SET \
                 attempts = CASE \
                     WHEN framework_axum_login_attempts.window_started_at <= NOW() - ($3 * INTERVAL '1 second') THEN 1 \
                     ELSE LEAST(framework_axum_login_attempts.attempts, $2) + 1 \
                 END, \
                 window_started_at = CASE \
                     WHEN framework_axum_login_attempts.window_started_at <= NOW() - ($3 * INTERVAL '1 second') THEN NOW() \
                     ELSE framework_axum_login_attempts.window_started_at \
                 END \
             RETURNING attempts <= $2",
        )
        .bind(Self::email_key(email))
        .bind(max_attempts)
        .bind(window.as_secs_f64())
        .fetch_one(&self.pool)
        .await
        .map_err(internal)?;

        // Nettoyage périodique des empreintes expirées pour borner la table.
        if self
            .cleanup_counter
            .fetch_add(1, Ordering::Relaxed)
            .is_multiple_of(500)
        {
            sqlx::query(
                "DELETE FROM framework_axum_login_attempts WHERE window_started_at < NOW() - INTERVAL '1 day'",
            )
            .execute(&self.pool)
            .await
            .map_err(internal)?;
        }
        Ok(allowed)
    }

    async fn clear(&self, email: &str) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM framework_axum_login_attempts WHERE email_hash = $1")
            .bind(Self::email_key(email))
            .execute(&self.pool)
            .await
            .map_err(internal)?;
        Ok(())
    }
}

fn internal(error: sqlx::Error) -> DomainError {
    DomainError::Internal(error.to_string())
}
