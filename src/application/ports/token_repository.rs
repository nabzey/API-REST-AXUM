use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::error::DomainError;

#[async_trait]
pub trait TokenRepository: Send + Sync {
    async fn save(
        &self,
        user_id: Uuid,
        token_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<(), DomainError>;
    async fn consume(&self, token_hash: &str) -> Result<Option<Uuid>, DomainError>;
}
