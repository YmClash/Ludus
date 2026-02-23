/// Application settings loaded from environment variables.
#[derive(Debug, Clone)]
pub struct Settings {
    pub server_host: String,
    pub server_port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub rake_percentage: f64,
}

impl Settings {
    /// Load settings from environment variables.
    pub fn from_env() -> Result<Self, String> {
        dotenvy::dotenv().ok();

        Ok(Self {
            server_host: std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: std::env::var("SERVER_PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .map_err(|e| format!("Invalid SERVER_PORT: {}", e))?,
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://ludus:ludus@localhost:5432/ludus".to_string()),
            redis_url: std::env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string()),
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "dev-secret-change-in-production".to_string()),
            rake_percentage: std::env::var("RAKE_PERCENTAGE")
                .unwrap_or_else(|_| "5.0".to_string())
                .parse()
                .map_err(|e| format!("Invalid RAKE_PERCENTAGE: {}", e))?,
        })
    }

    pub fn server_addr(&self) -> String {
        format!("{}:{}", self.server_host, self.server_port)
    }
}
