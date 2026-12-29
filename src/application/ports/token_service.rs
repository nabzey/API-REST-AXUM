use chrono::Duration;
use uuid::Uuid;

use crate::domain::error::DomainError;

pub trait TokenService: Send + Sync {
    fn create_access_token(&self, user_id: Uuid, ttl: Duration) -> Result<String, DomainError>;
    fn verify_access_token(&self, token: &str) -> Result<Uuid, DomainError>;
    fn create_refresh_token(&self) -> String;
    fn hash_refresh_token(&self, token: &str) -> String;
}
