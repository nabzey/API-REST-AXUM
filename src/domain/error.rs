use thiserror::Error;

#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Cet Email est deja utilise ")]
    EmailAlredyExists,
    #[error("Email ou Mot de passe incorrect")]
    InvalidCredentials,
    #[error("Token invalide ou expiré")]
    InvalidToken,
    #[error("Ressource intouvable")]
    ResourceNotFound,
    #[error("Erreur interne : {0}")]
    Internal(String),
}
