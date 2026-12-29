use std::{env, io, net::SocketAddr};

/// Configuration minimale du serveur HTTP.
#[derive(Clone, Debug)]
pub struct FrameworkConfig {
    pub bind_address: SocketAddr,
}

impl FrameworkConfig {
    /// Crée une configuration explicite.
    pub fn new(bind_address: SocketAddr) -> Self {
        Self { bind_address }
    }

    /// Lit `BIND_ADDRESS` depuis l’environnement, avec `127.0.0.1:3000` par défaut.
    /// Le fichier `.env` est chargé s’il est présent.
    pub fn from_env() -> io::Result<Self> {
        dotenvy::dotenv().ok();
        let bind_address = env::var("BIND_ADDRESS")
            .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
            .parse()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        Ok(Self { bind_address })
    }
}

impl Default for FrameworkConfig {
    fn default() -> Self {
        Self::new("127.0.0.1:3000".parse().expect("adresse par défaut valide"))
    }
}
