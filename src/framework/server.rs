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
        let listener = bind_listener(&self.config).await?;
        let address = listener.local_addr()?;
        tracing::info!(%address, "Serveur HTTP démarré");
        self.serve_listener(listener).await
    }

    /// Démarre le serveur sur un listener fourni (utile pour tests et intégrations).
    pub async fn serve_listener(self, listener: TcpListener) -> io::Result<()> {
        axum::serve(listener, self.router).await
    }
}

async fn bind_listener(config: &FrameworkConfig) -> io::Result<TcpListener> {
    match TcpListener::bind(config.bind_address).await {
        Ok(listener) => Ok(listener),
        Err(error) if error.kind() == io::ErrorKind::AddrInUse && config.fallback_to_ephemeral => {
            TcpListener::bind(std::net::SocketAddr::new(config.bind_address.ip(), 0)).await
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::bind_listener;
    use crate::framework::FrameworkConfig;
    use std::net::SocketAddr;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn uses_an_ephemeral_port_when_the_requested_port_is_taken() {
        let occupied = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = occupied.local_addr().unwrap();
        let config = FrameworkConfig::new(address);

        let listener = bind_listener(&config).await.unwrap();
        assert_eq!(listener.local_addr().unwrap().ip(), address.ip());
        assert_ne!(listener.local_addr().unwrap().port(), address.port());
    }

    #[tokio::test]
    async fn can_disable_the_ephemeral_port_fallback() {
        let occupied = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = occupied.local_addr().unwrap();
        let config = FrameworkConfig::new(SocketAddr::new(address.ip(), address.port()))
            .fallback_to_ephemeral(false);

        let error = bind_listener(&config).await.unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
    }
}
