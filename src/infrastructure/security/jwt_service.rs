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
    pub fn new(secret: impl AsRef<[u8]>) -> Self {
        Self {
            secret: secret.as_ref().to_vec(),
        }
    }
}
#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
    iat: usize,
}
impl TokenService for JwtService {
    fn create_access_token(&self, user_id: Uuid) -> Result<String, DomainError> {
        let now = chrono::Utc::now().timestamp() as usize;
        let key = EncodingKey::from_secret(&self.secret)
            .map_err(|_| DomainError::Internal("Clé JWT invalide".into()))?;
        encode(
            &Header::default(),
            &Claims {
                sub: user_id.to_string(),
                iat: now,
                exp: now + 900,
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
