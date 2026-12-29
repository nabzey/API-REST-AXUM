//! Bibliothèque de base pour créer des API HTTP avec Axum.
//!
//! Le framework assemble les composants HTTP d’Axum sans imposer de modèle métier.

pub mod framework;

#[cfg(feature = "auth")]
mod application;
#[cfg(feature = "auth")]
mod config;
#[cfg(feature = "auth")]
mod domain;
#[cfg(feature = "auth")]
mod infrastructure;

/// Surface publique réduite de l’authentification, activée avec la feature `auth`.
#[cfg(feature = "auth")]
pub mod auth;

/// Imports courants pour construire une API Axum avec ce framework.
pub mod prelude {
    #[cfg(feature = "auth")]
    pub use crate::auth;
    pub use crate::framework::{Framework, FrameworkConfig, FrameworkError};
    pub use axum::{Json, Router, extract, middleware, response, routing};
}
