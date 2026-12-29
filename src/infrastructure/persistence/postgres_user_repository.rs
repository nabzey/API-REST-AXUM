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
        sqlx::query("INSERT INTO users (id,email,password_hash,created_at) VALUES ($1,$2,$3,$4)")
            .bind(user.id)
            .bind(&user.email)
            .bind(&user.password_hash)
            .bind(user.created_at)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                if let sqlx::Error::Database(db) = &e {
                    if db.constraint() == Some("users_email_key") {
                        return DomainError::EmailAlreadyUsed;
                    }
                }
                DomainError::Internal(e.to_string())
            })?;
        Ok(())
    }
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let row = sqlx::query_as::<_, (Uuid, String, String, chrono::DateTime<chrono::Utc>)>(
            "SELECT id,email,password_hash,created_at FROM users WHERE email=$1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Internal(e.to_string()))?;
        Ok(row.map(|(id, email, password_hash, created_at)| User {
            id,
            email,
            password_hash,
            created_at,
        }))
    }
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, DomainError> {
        let row = sqlx::query_as::<_, (Uuid, String, String, chrono::DateTime<chrono::Utc>)>(
            "SELECT id,email,password_hash,created_at FROM users WHERE id=$1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Internal(e.to_string()))?;
        Ok(row.map(|(id, email, password_hash, created_at)| User {
            id,
            email,
            password_hash,
            created_at,
        }))
    }
}
