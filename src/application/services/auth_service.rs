use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration as StdDuration, Instant},
};

use async_trait::async_trait;
use chrono::{Duration, Utc};
use uuid::Uuid;
use validator::Validate;

use crate::application::ports::{
    login_attempt_repository::LoginAttemptRepository, password_hasher::PasswordHasher,
    token_repository::TokenRepository, token_service::TokenService,
    user_repository::UserRepository,
};
use crate::domain::{error::DomainError, user::User};

pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
}

#[derive(Clone, Debug)]
pub struct AuthConfig {
    pub access_token_ttl: Duration,
    pub refresh_token_ttl: Duration,
    pub max_login_attempts: u32,
    pub login_window: StdDuration,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            access_token_ttl: Duration::minutes(15),
            refresh_token_ttl: Duration::days(7),
            max_login_attempts: 5,
            login_window: StdDuration::from_secs(15 * 60),
        }
    }
}

#[derive(Default)]
struct AttemptState {
    attempts: u32,
    window_started_at: Option<Instant>,
}

#[derive(Default)]
pub struct InMemoryLoginAttemptRepository {
    attempts: Mutex<HashMap<String, AttemptState>>,
}

#[async_trait]
impl LoginAttemptRepository for InMemoryLoginAttemptRepository {
    async fn take_attempt(
        &self,
        key: &str,
        max_attempts: u32,
        window: StdDuration,
    ) -> Result<bool, DomainError> {
        let mut attempts = self.attempts.lock().map_err(|_| {
            DomainError::Internal("Verrou de limitation de connexion indisponible".into())
        })?;
        attempts.retain(|_, state| {
            state
                .window_started_at
                .is_some_and(|first| first.elapsed() < window)
        });
        if !attempts.contains_key(key) && attempts.len() >= 4096 {
            if let Some(oldest_key) = attempts
                .iter()
                .min_by_key(|(_, state)| state.window_started_at)
                .map(|(email, _)| email.clone())
            {
                attempts.remove(&oldest_key);
            }
        }
        let state = attempts.entry(key.to_owned()).or_default();
        if state
            .window_started_at
            .is_none_or(|first| first.elapsed() >= window)
        {
            state.window_started_at = Some(Instant::now());
            state.attempts = 0;
        }
        if state.attempts >= max_attempts {
            return Ok(false);
        }
        state.attempts += 1;
        Ok(true)
    }

    async fn clear(&self, key: &str) -> Result<(), DomainError> {
        self.attempts
            .lock()
            .map_err(|_| {
                DomainError::Internal("Verrou de limitation de connexion indisponible".into())
            })?
            .remove(key);
        Ok(())
    }
}

pub struct AuthService {
    users: Arc<dyn UserRepository>,
    tokens: Arc<dyn TokenRepository>,
    hasher: Arc<dyn PasswordHasher>,
    jwt: Arc<dyn TokenService>,
    config: AuthConfig,
    login_attempts: Arc<dyn LoginAttemptRepository>,
}

impl AuthService {
    pub fn new(
        users: Arc<dyn UserRepository>,
        tokens: Arc<dyn TokenRepository>,
        hasher: Arc<dyn PasswordHasher>,
        jwt: Arc<dyn TokenService>,
        config: AuthConfig,
    ) -> Result<Self, DomainError> {
        Self::with_login_attempt_repository(
            users,
            tokens,
            hasher,
            jwt,
            Arc::new(InMemoryLoginAttemptRepository::default()),
            config,
        )
    }

    pub fn with_login_attempt_repository(
        users: Arc<dyn UserRepository>,
        tokens: Arc<dyn TokenRepository>,
        hasher: Arc<dyn PasswordHasher>,
        jwt: Arc<dyn TokenService>,
        login_attempts: Arc<dyn LoginAttemptRepository>,
        config: AuthConfig,
    ) -> Result<Self, DomainError> {
        if config.access_token_ttl <= Duration::zero()
            || config.refresh_token_ttl <= Duration::zero()
            || config.max_login_attempts == 0
            || config.max_login_attempts > i32::MAX as u32
            || config.login_window.is_zero()
        {
            return Err(DomainError::Validation(
                "La configuration d’authentification doit avoir des durées et une limite positives"
                    .into(),
            ));
        }
        Ok(Self {
            users,
            tokens,
            hasher,
            jwt,
            config,
            login_attempts,
        })
    }

    pub fn token_service(&self) -> Arc<dyn TokenService> {
        self.jwt.clone()
    }

    pub async fn get_user(&self, id: Uuid) -> Result<User, DomainError> {
        self.users
            .find_by_id(id)
            .await?
            .ok_or(DomainError::NotFound)
    }

    pub async fn register(&self, email: String, password: String) -> Result<User, DomainError> {
        let email = normalize_email(email);
        validate_credentials(&email, &password)?;
        if self.users.find_by_email(&email).await?.is_some() {
            return Err(DomainError::EmailAlreadyUsed);
        }
        let password_hash = self.hasher.hash(&password).await?;
        let user = User::new(email, password_hash);
        // La contrainte UNIQUE en base reste l’arbitre en cas de deux inscriptions simultanées.
        self.users.create(&user).await?;
        Ok(user)
    }

    pub async fn login(&self, email: String, password: String) -> Result<TokenPair, DomainError> {
        let email = normalize_email(email);
        validate_credentials(&email, &password)?;
        let key = email.clone();
        if !self
            .login_attempts
            .take_attempt(
                &key,
                self.config.max_login_attempts,
                self.config.login_window,
            )
            .await?
        {
            return Err(DomainError::TooManyAttempts);
        }
        let user = self.users.find_by_email(&email).await?;
        let Some(user) = user else {
            return Err(DomainError::InvalidCredentials);
        };
        if !self.hasher.verify(&password, user.password_hash()).await? {
            return Err(DomainError::InvalidCredentials);
        }
        self.login_attempts.clear(&key).await?;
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
        let access_token = self
            .jwt
            .create_access_token(user_id, self.config.access_token_ttl)?;
        let refresh_token = self.jwt.create_refresh_token();
        let hash = self.jwt.hash_refresh_token(&refresh_token);
        let expires_at = Utc::now()
            .checked_add_signed(self.config.refresh_token_ttl)
            .ok_or_else(|| {
                DomainError::Validation("La durée du refresh token est trop grande".into())
            })?;
        self.tokens.save(user_id, &hash, expires_at).await?;
        Ok(TokenPair {
            access_token,
            refresh_token,
        })
    }
}

fn normalize_email(email: String) -> String {
    email.trim().to_lowercase()
}

#[derive(Validate)]
struct Credentials {
    #[validate(email)]
    email: String,
    #[validate(length(min = 8, max = 128))]
    password: String,
}

fn validate_credentials(email: &str, password: &str) -> Result<(), DomainError> {
    Credentials {
        email: email.to_owned(),
        password: password.to_owned(),
    }
    .validate()
    .map_err(|error| DomainError::Validation(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::{AuthConfig, InMemoryLoginAttemptRepository, validate_credentials};
    use crate::application::ports::login_attempt_repository::LoginAttemptRepository;
    use crate::domain::error::DomainError;
    use std::time::Duration;

    #[test]
    fn rejects_bad_email_and_short_password() {
        assert!(matches!(
            validate_credentials("not-an-email", "a-long-password"),
            Err(DomainError::Validation(_))
        ));
        assert!(matches!(
            validate_credentials("user@example.com", "short"),
            Err(DomainError::Validation(_))
        ));
        assert!(validate_credentials("user@example.com", "long-enough-password").is_ok());
    }

    #[tokio::test]
    async fn login_attempts_are_limited_and_can_be_cleared_after_success() {
        let limiter = InMemoryLoginAttemptRepository::default();
        assert!(
            limiter
                .take_attempt("user@example.com", 2, Duration::from_secs(60))
                .await
                .unwrap()
        );
        assert!(
            limiter
                .take_attempt("user@example.com", 2, Duration::from_secs(60))
                .await
                .unwrap()
        );
        assert!(
            !limiter
                .take_attempt("user@example.com", 2, Duration::from_secs(60))
                .await
                .unwrap()
        );
        limiter.clear("user@example.com").await.unwrap();
        assert!(
            limiter
                .take_attempt("user@example.com", 2, Duration::from_secs(60))
                .await
                .unwrap()
        );
    }

    #[test]
    fn default_token_lifetimes_are_configurable() {
        let mut config = AuthConfig::default();
        assert_eq!(config.access_token_ttl.num_minutes(), 15);
        assert_eq!(config.refresh_token_ttl.num_days(), 7);
        config.access_token_ttl = chrono::Duration::minutes(3);
        config.refresh_token_ttl = chrono::Duration::days(2);
        assert_eq!(config.access_token_ttl.num_minutes(), 3);
        assert_eq!(config.refresh_token_ttl.num_days(), 2);
    }
}
