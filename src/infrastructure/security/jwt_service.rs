use crate::{application::ports::token_service::TokenService, domain::error::DomainError};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Clone)]
pub struct JwtService {
    secret: Vec<u8>,
}
impl JwtService {
    pub fn try_new(secret: impl AsRef<[u8]>) -> Result<Self, DomainError> {
        let secret = secret.as_ref();
        if secret.len() < 32 {
            return Err(DomainError::Validation(
                "JWT_SECRET doit contenir au moins 32 octets".into(),
            ));
        }
        Ok(Self {
            secret: secret.to_vec(),
        })
    }
}
#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
    iat: usize,
}
impl TokenService for JwtService {
    fn create_access_token(
        &self,
        user_id: Uuid,
        ttl: chrono::Duration,
    ) -> Result<String, DomainError> {
        let now = chrono::Utc::now().timestamp();
        if ttl <= chrono::Duration::zero() {
            return Err(DomainError::Validation(
                "La durée du token d’accès doit être positive".into(),
            ));
        }
        let key = EncodingKey::from_secret(&self.secret)
            .map_err(|_| DomainError::Internal("Clé JWT invalide".into()))?;
        encode(
            &Header::default(),
            &Claims {
                sub: user_id.to_string(),
                iat: now as usize,
                exp: now.saturating_add(ttl.num_seconds()) as usize,
            },
            &key,
        )
        .map_err(|_| DomainError::Internal("Impossible de créer le token".into()))
    }
    fn verify_access_token(&self, token: &str) -> Result<Uuid, DomainError> {
        let key = DecodingKey::from_secret(&self.secret).map_err(|_| DomainError::InvalidToken)?;
        let c = decode::<Claims>(token, &key, &Validation::default())
            .map_err(|_| DomainError::InvalidToken)?;
        Uuid::parse_str(&c.claims.sub).map_err(|_| DomainError::InvalidToken)
    }
    fn create_refresh_token(&self) -> String {
        Uuid::new_v4().to_string() + &Uuid::new_v4().to_string()
    }
    fn hash_refresh_token(&self, token: &str) -> String {
        Sha256::digest(token.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::JwtService;
    use crate::{application::ports::token_service::TokenService, domain::error::DomainError};
    use chrono::Duration;
    use uuid::Uuid;

    #[test]
    fn rejects_secrets_shorter_than_32_bytes() {
        assert!(matches!(
            JwtService::try_new("x".repeat(31)),
            Err(DomainError::Validation(_))
        ));
        assert!(JwtService::try_new("x".repeat(32)).is_ok());
    }

    #[test]
    fn signs_tokens_with_the_configured_lifetime() {
        let jwt = JwtService::try_new("x".repeat(32)).unwrap();
        let user_id = Uuid::new_v4();
        let token = jwt
            .create_access_token(user_id, Duration::minutes(2))
            .unwrap();
        assert_eq!(jwt.verify_access_token(&token).unwrap(), user_id);
        assert!(matches!(
            jwt.create_access_token(user_id, Duration::zero()),
            Err(DomainError::Validation(_))
        ));
    }
}
