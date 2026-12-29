use thiserror::Error;

#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Cet email est déjà utilisé")]
    EmailAlreadyUsed,
    #[error("Email ou Mot de passe incorrect")]
    InvalidCredentials,
    #[error("Trop de tentatives de connexion, réessaie plus tard")]
    TooManyAttempts,
    #[error("Token invalide ou expiré")]
    InvalidToken,
    #[error("Ressource introuvable")]
    NotFound,
    #[error("Données invalides : {0}")]
    Validation(String),
    #[error("Erreur interne : {0}")]
    Internal(String),
}
