use crate::{application::ports::password_hasher::PasswordHasher, domain::error::DomainError};
use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher as _, PasswordVerifier, phc::PasswordHash},
};
use async_trait::async_trait;

#[derive(Default)]
pub struct Argon2Hasher;

#[async_trait]
impl PasswordHasher for Argon2Hasher {
    async fn hash(&self, password: &str) -> Result<String, DomainError> {
        let password = password.to_owned();
        tokio::task::spawn_blocking(move || hash_password(&password))
            .await
            .map_err(|error| DomainError::Internal(format!("Tâche Argon2 interrompue : {error}")))?
    }

    async fn verify(&self, password: &str, hash: &str) -> Result<bool, DomainError> {
        let password = password.to_owned();
        let hash = hash.to_owned();
        tokio::task::spawn_blocking(move || verify_password(&password, &hash))
            .await
            .map_err(|error| DomainError::Internal(format!("Tâche Argon2 interrompue : {error}")))?
    }
}

fn hash_password(password: &str) -> Result<String, DomainError> {
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, Params::default());
    argon2
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| DomainError::Internal(format!("Échec du hachage Argon2 : {error}")))
}

fn verify_password(password: &str, hash: &str) -> Result<bool, DomainError> {
    let parsed = PasswordHash::new(hash)
        .map_err(|error| DomainError::Internal(format!("Empreinte Argon2 invalide : {error}")))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, Params::default());
    Ok(argon2.verify_password(password.as_bytes(), &parsed).is_ok())
}

#[cfg(test)]
mod tests {
    use super::Argon2Hasher;
    use crate::application::ports::password_hasher::PasswordHasher;

    #[tokio::test]
    async fn hashes_and_verifies_without_running_argon2_on_the_async_worker() {
        let hasher = Argon2Hasher;
        let hash = hasher.hash("a-long-password").await.unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(hasher.verify("a-long-password", &hash).await.unwrap());
        assert!(!hasher.verify("another-password", &hash).await.unwrap());
    }
}
