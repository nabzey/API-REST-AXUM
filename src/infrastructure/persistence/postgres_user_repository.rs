use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::ports::user_repository::UserRepository,
    domain::{error::DomainError, user::User},
};

pub struct PostgresUserRepository {
    pool: PgPool,
}
impl PostgresUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn create(&self, user: &User) -> Result<(), DomainError> {
        sqlx::query("INSERT INTO framework_axum_users (id,email,password_hash,created_at) VALUES ($1,$2,$3,$4)")
            .bind(user.id)
            .bind(&user.email)
            .bind(user.password_hash())
            .bind(user.created_at)
            .execute(&self.pool)
            .await
            .map_err(map_create_error)?;
        Ok(())
    }
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let row = sqlx::query_as::<_, (Uuid, String, String, chrono::DateTime<chrono::Utc>)>(
            "SELECT id,email,password_hash,created_at FROM framework_axum_users WHERE email=$1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Internal(e.to_string()))?;
        Ok(row.map(|(id, email, password_hash, created_at)| {
            User::from_persisted(id, email, password_hash, created_at)
        }))
    }
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, DomainError> {
        let row = sqlx::query_as::<_, (Uuid, String, String, chrono::DateTime<chrono::Utc>)>(
            "SELECT id,email,password_hash,created_at FROM framework_axum_users WHERE id=$1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Internal(e.to_string()))?;
        Ok(row.map(|(id, email, password_hash, created_at)| {
            User::from_persisted(id, email, password_hash, created_at)
        }))
    }
}

fn map_create_error(error: sqlx::Error) -> DomainError {
    if let sqlx::Error::Database(database_error) = &error
        && is_email_unique_violation(
            database_error.code().as_deref().unwrap_or_default(),
            database_error.constraint(),
        )
    {
        return DomainError::EmailAlreadyUsed;
    }
    DomainError::Internal(error.to_string())
}

fn is_email_unique_violation(code: &str, constraint: Option<&str>) -> bool {
    code == "23505" && constraint == Some("framework_axum_users_email_key")
}

#[cfg(test)]
mod tests {
    #[test]
    fn maps_only_the_namespaced_email_unique_violation() {
        assert!(super::is_email_unique_violation(
            "23505",
            Some("framework_axum_users_email_key")
        ));
        assert!(!super::is_email_unique_violation(
            "23505",
            Some("another_unique_key")
        ));
        assert!(!super::is_email_unique_violation(
            "23503",
            Some("framework_axum_users_email_key")
        ));
    }
}
