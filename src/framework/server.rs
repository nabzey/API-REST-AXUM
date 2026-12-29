use std::{io, net::SocketAddr};

use axum::Router;
use tokio::net::TcpListener;
#[cfg(feature = "swagger")]
use utoipa::openapi::OpenApi;
#[cfg(feature = "swagger")]
use utoipa_swagger_ui::SwaggerUi;

use super::FrameworkConfig;

/// Assemble des routeurs Axum, ajoute éventuellement Swagger et démarre le serveur.
pub struct Framework {
    config: FrameworkConfig,
    router: Router,
}

impl Framework {
    pub fn new(config: FrameworkConfig) -> Self {
        Self {
            config,
            router: Router::new(),
        }
    }

    pub fn from_env() -> io::Result<Self> {
        Ok(Self::new(FrameworkConfig::from_env()?))
    }

    /// Fusionne les routes d’une application Axum dans le serveur.
    pub fn merge(mut self, router: Router) -> Self {
        self.router = self.router.merge(router);
        self
    }

    /// Monte la spécification OpenAPI et Swagger UI.
    #[cfg(feature = "swagger")]
    pub fn swagger(mut self, document: OpenApi) -> Self {
        self.router = self
            .router
            .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", document));
        self
    }

    pub fn bind_address(&self) -> SocketAddr {
        self.config.bind_address
    }

    /// Démarre l’écoute HTTP sur l’adresse configurée.
    pub async fn serve(self) -> io::Result<()> {
        let listener = TcpListener::bind(self.config.bind_address).await?;
        self.serve_listener(listener).await
    }

    /// Démarre le serveur sur un listener fourni (utile pour tests et intégrations).
    pub async fn serve_listener(self, listener: TcpListener) -> io::Result<()> {
        axum::serve(listener, self.router).await
    }
}
