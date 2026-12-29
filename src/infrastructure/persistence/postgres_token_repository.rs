use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{application::ports::token_repository::TokenRepository, domain::error::DomainError};

pub struct PostgresTokenRepository {
    pool: PgPool,
}
impl PostgresTokenRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TokenRepository for PostgresTokenRepository {
    async fn save(
        &self,
        user_id: Uuid,
        token_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        sqlx::query("INSERT INTO framework_axum_refresh_tokens (token_hash,user_id,expires_at) VALUES ($1,$2,$3)")
            .bind(token_hash)
            .bind(user_id)
            .bind(expires_at)
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;
        Ok(())
    }
    async fn consume(&self, token_hash: &str) -> Result<Option<Uuid>, DomainError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;
        let user_id = sqlx::query_scalar::<_,Uuid>("DELETE FROM framework_axum_refresh_tokens WHERE token_hash=$1 AND expires_at > NOW() RETURNING user_id")
            .bind(token_hash).fetch_optional(&mut *tx).await.map_err(|e| DomainError::Internal(e.to_string()))?;
        tx.commit()
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;
        Ok(user_id)
    }
}
