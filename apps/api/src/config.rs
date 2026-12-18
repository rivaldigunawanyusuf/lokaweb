use std::env;

#[derive(Clone)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub db_max_connections: u32,
    pub meta_ai_api_key: Option<String>,
    pub gemini_api_key: Option<String>,
    pub openai_api_key: Option<String>,
    pub openrouter_api_key: Option<String>,
    pub cookie_secure: bool,
    pub uploads_dir: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(8080);

        let database_url = env::var("DATABASE_URL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "postgres://postgres:postgres@127.0.0.1:5432/lokaweb".to_string());

        let db_max_connections = env::var("DB_MAX_CONNECTIONS")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|&n| n > 0 && n <= 100)
            .unwrap_or(20);

        let opt = |key: &str| {
            env::var(key)
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };

        let cookie_secure = env::var("COOKIE_SECURE")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        let uploads_dir = env::var("UPLOADS_DIR")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "data/uploads".to_string());

        Self {
            port,
            database_url,
            db_max_connections,
            meta_ai_api_key: opt("META_AI_API_KEY"),
            gemini_api_key: opt("GEMINI_API_KEY"),
            openai_api_key: opt("OPENAI_API_KEY"),
            openrouter_api_key: opt("OPENROUTER_API_KEY"),
            cookie_secure,
            uploads_dir,
        }
    }
}

impl std::fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mask_opt = |v: &Option<String>| {
            if v.is_some() {
                Some("[REDACTED]")
            } else {
                None
            }
        };
        f.debug_struct("AppConfig")
            .field("port", &self.port)
            .field("database_url", &"[REDACTED]")
            .field("db_max_connections", &self.db_max_connections)
            .field("meta_ai_api_key", &mask_opt(&self.meta_ai_api_key))
            .field("gemini_api_key", &mask_opt(&self.gemini_api_key))
            .field("openai_api_key", &mask_opt(&self.openai_api_key))
            .field("openrouter_api_key", &mask_opt(&self.openrouter_api_key))
            .field("cookie_secure", &self.cookie_secure)
            .field("uploads_dir", &self.uploads_dir)
            .finish()
    }
}
