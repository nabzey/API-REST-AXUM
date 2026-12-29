use crate::{application::ports::password_hasher::PasswordHasher, domain::error::DomainError};
use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher as _, PasswordVerifier, phc::PasswordHash},
};

#[derive(Default)]
pub struct Argon2Hasher;

impl PasswordHasher for Argon2Hasher {
    fn hash(&self, password: &str) -> Result<String, DomainError> {
        // Argon2id v1.3 est conçu pour le stockage des mots de passe.
        // hash_password génère le sel aléatoire et l’inclut dans l’empreinte.
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, Params::default());

        argon2
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|error| DomainError::Internal(format!("Échec du hachage Argon2 : {error}")))
    }

    fn verify(&self, password: &str, hash: &str) -> Result<bool, DomainError> {
        let parsed_hash = PasswordHash::new(hash).map_err(|error| {
            DomainError::Internal(format!("Empreinte Argon2 invalide : {error}"))
        })?;

        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, Params::default());

        Ok(argon2
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }
}
