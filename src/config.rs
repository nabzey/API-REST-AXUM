#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub bind_address: String,
}
impl Config {
    pub fn from_env() -> Result<Self, String> {
        dotenvy::dotenv().ok();
        let database_url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL est requis")?;
        let jwt_secret = std::env::var("JWT_SECRET").map_err(|_| "JWT_SECRET est requis")?;
        if jwt_secret.len() < 32 {
            return Err("JWT_SECRET doit contenir au moins 32 caractères".into());
        }
        let bind_address =
            std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:3000".into());
        Ok(Self {
            database_url,
            jwt_secret,
            bind_address,
        })
    }
}
