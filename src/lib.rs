//! Bibliothèque de base pour créer des API HTTP avec Axum.
//!
//! Le framework assemble les composants HTTP d’Axum sans imposer de modèle métier.

pub mod framework;

/// Application d’authentification de référence, activée par la feature `auth`.
#[cfg(feature = "auth")]
pub mod application;
#[cfg(feature = "auth")]
pub mod config;
#[cfg(feature = "auth")]
pub mod domain;
#[cfg(feature = "auth")]
pub mod infrastructure;

/// Imports courants pour construire une API Axum avec ce framework.
pub mod prelude {
    pub use crate::framework::{Framework, FrameworkConfig, FrameworkError};
    #[cfg(feature = "auth")]
    pub use crate::{application, config, domain, infrastructure};
    pub use axum::{Json, Router, extract, middleware, response, routing};
}
