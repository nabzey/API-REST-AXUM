use std::time::Duration;

use async_trait::async_trait;

use crate::domain::error::DomainError;

/// Persiste une tentative de connexion et indique si elle reste autorisée.
#[async_trait]
pub trait LoginAttemptRepository: Send + Sync {
    async fn take_attempt(
        &self,
        email: &str,
        max_attempts: u32,
        window: Duration,
    ) -> Result<bool, DomainError>;

    async fn clear(&self, email: &str) -> Result<(), DomainError>;
}
