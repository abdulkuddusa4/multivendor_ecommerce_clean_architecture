use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url:          String,
    pub host:                  String,
    pub port:                  u16,
    pub jwt_secret:            String,
    pub jwt_expiry_hours:      u32,
    pub stripe_secret_key:     String,
    pub stripe_webhook_secret: String,
    pub cors_origin:           String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            database_url:          require("DATABASE_URL")?,
            host:                  env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port:                  env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .map_err(|_| "PORT must be a valid number".to_string())?,
            jwt_secret:            require("JWT_SECRET")?,
            jwt_expiry_hours:      env::var("JWT_EXPIRY_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()
                .map_err(|_| "JWT_EXPIRY_HOURS must be a number".to_string())?,
            stripe_secret_key:     require("STRIPE_SECRET_KEY")?,
            stripe_webhook_secret: require("STRIPE_WEBHOOK_SECRET")?,
            cors_origin:           env::var("CORS_ORIGIN").unwrap_or_else(|_| "*".to_string()),
        })
    }
}

fn require(key: &str) -> Result<String, String> {
    env::var(key).map_err(|_| format!("Missing required env var: {key}"))
}
