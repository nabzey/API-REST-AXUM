use std::sync::Arc;

use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::application::ports::{
    password_hasher::PasswordHasher, token_repository::TokenRepository,
    token_service::TokenService, user_repository::UserRepository,
};
use crate::domain::{error::DomainError, user::User};

pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
}

pub struct AuthService {
    pub users: Arc<dyn UserRepository>,
    pub tokens: Arc<dyn TokenRepository>,
    pub hasher: Arc<dyn PasswordHasher>,
    pub jwt: Arc<dyn TokenService>,
}

impl AuthService {
    pub async fn register(&self, email: String, password: String) -> Result<User, DomainError> {
        let email = email.trim().to_lowercase();
        if self.users.find_by_email(&email).await?.is_some() {
            return Err(DomainError::EmailAlreadyUsed);
        }
        let user = User::new(email, self.hasher.hash(&password)?);
        self.users.create(&user).await?; // ? = s'il y a une erreur, on la renvoie
        Ok(user)
    }

    pub async fn login(&self, email: String, password: String) -> Result<TokenPair, DomainError> {
        let email = email.trim().to_lowercase();
        let user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or(DomainError::InvalidCredentials)?;
        if !self.hasher.verify(&password, &user.password_hash)? {
            return Err(DomainError::InvalidCredentials);
        }
        self.issue_tokens(user.id).await
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<TokenPair, DomainError> {
        let hash = self.jwt.hash_refresh_token(refresh_token);
        let user_id = self
            .tokens
            .consume(&hash)
            .await?
            .ok_or(DomainError::InvalidToken)?;
        self.issue_tokens(user_id).await
    }

    pub async fn logout(&self, refresh_token: &str) -> Result<(), DomainError> {
        let hash = self.jwt.hash_refresh_token(refresh_token);
        self.tokens.consume(&hash).await?;
        Ok(())
    }

    async fn issue_tokens(&self, user_id: Uuid) -> Result<TokenPair, DomainError> {
        let access_token = self.jwt.create_access_token(user_id)?;
        let refresh_token = self.jwt.create_refresh_token();
        let hash = self.jwt.hash_refresh_token(&refresh_token);
        let expires_at = Utc::now() + Duration::days(7);
        self.tokens.save(user_id, &hash, expires_at).await?;
        Ok(TokenPair {
            access_token,
            refresh_token,
        })
    }
}
