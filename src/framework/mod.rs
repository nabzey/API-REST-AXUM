//! Composants réutilisables pour composer et démarrer une API Axum.

pub mod config;
pub mod error;
pub mod server;

pub use config::FrameworkConfig;
pub use error::FrameworkError;
pub use server::Framework;
