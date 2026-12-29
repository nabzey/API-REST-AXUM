#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub bind_address: String,
    pub auth: crate::application::services::auth_service::AuthConfig,
}
impl Config {
    pub fn from_env() -> Result<Self, String> {
        dotenvy::dotenv().ok();
        let database_url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL est requis")?;
        let jwt_secret = std::env::var("JWT_SECRET").map_err(|_| "JWT_SECRET est requis")?;
        if jwt_secret.len() < 32 {
            return Err("JWT_SECRET doit contenir au moins 32 octets".into());
        }
        let bind_address =
            std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:3000".into());
        let access_token_ttl = env_u64("ACCESS_TOKEN_TTL_SECONDS", 900)?;
        let refresh_token_ttl = env_u64("REFRESH_TOKEN_TTL_SECONDS", 604_800)?;
        let login_window = env_u64("LOGIN_WINDOW_SECONDS", 900)?;
        let max_login_attempts = std::env::var("LOGIN_MAX_ATTEMPTS")
            .ok()
            .map(|value| {
                value
                    .parse::<u32>()
                    .map_err(|_| "LOGIN_MAX_ATTEMPTS doit être un entier positif")
            })
            .transpose()?
            .unwrap_or(5);
        if access_token_ttl == 0
            || refresh_token_ttl == 0
            || login_window == 0
            || max_login_attempts == 0
        {
            return Err("Les durées et limites d’authentification doivent être positives".into());
        }
        let access_seconds = i64::try_from(access_token_ttl)
            .map_err(|_| "ACCESS_TOKEN_TTL_SECONDS est trop grand")?;
        let refresh_seconds = i64::try_from(refresh_token_ttl)
            .map_err(|_| "REFRESH_TOKEN_TTL_SECONDS est trop grand")?;
        let auth = crate::application::services::auth_service::AuthConfig {
            access_token_ttl: chrono::Duration::seconds(access_seconds),
            refresh_token_ttl: chrono::Duration::seconds(refresh_seconds),
            max_login_attempts,
            login_window: std::time::Duration::from_secs(login_window),
        };
        Ok(Self {
            database_url,
            jwt_secret,
            bind_address,
            auth,
        })
    }
}

fn env_u64(name: &'static str, default: u64) -> Result<u64, String> {
    std::env::var(name)
        .ok()
        .map(|value| {
            value
                .parse::<u64>()
                .map_err(|_| format!("{name} doit être un entier positif"))
        })
        .transpose()
        .map(|value| value.unwrap_or(default))
}
