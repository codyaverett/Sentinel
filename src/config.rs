use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub processing: ProcessingConfig,
    pub retention: RetentionConfig,
    pub security: SecurityConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    #[serde(default = "default_database_url")]
    pub url: String,
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProcessingConfig {
    #[serde(default = "default_worker_count")]
    pub worker_count: usize,
    #[serde(default = "default_queue_size")]
    pub queue_size: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RetentionConfig {
    #[serde(default = "default_event_retention")]
    pub event_retention_days: i64,
    #[serde(default = "default_resolved_issue_retention")]
    pub resolved_issue_retention_days: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SecurityConfig {
    pub secret_key: String,
    #[serde(default = "default_allowed_origins")]
    pub allowed_origins: Vec<String>,
}

// Default values
fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    8080
}

fn default_database_url() -> String {
    "sqlite://./sentinel.db".to_string()
}

fn default_max_connections() -> u32 {
    5
}

fn default_worker_count() -> usize {
    4
}

fn default_queue_size() -> usize {
    10000
}

fn default_event_retention() -> i64 {
    90
}

fn default_resolved_issue_retention() -> i64 {
    30
}

fn default_allowed_origins() -> Vec<String> {
    vec!["*".to_string()]
}

impl Config {
    /// Load configuration from file or environment variables
    pub fn load() -> Result<Self> {
        // Try to load from sentinel.toml first
        let config_builder = config::Config::builder()
            .add_source(config::File::with_name("sentinel").required(false))
            .add_source(config::Environment::with_prefix("SENTINEL").separator("__"))
            .set_default("server.host", default_host())?
            .set_default("server.port", default_port())?
            .set_default("database.url", default_database_url())?
            .set_default("database.max_connections", default_max_connections())?
            .set_default("processing.worker_count", default_worker_count() as i64)?
            .set_default("processing.queue_size", default_queue_size() as i64)?
            .set_default("retention.event_retention_days", default_event_retention())?
            .set_default("retention.resolved_issue_retention_days", default_resolved_issue_retention())?
            .set_default("security.secret_key", "change-me-in-production")?
            .set_default("security.allowed_origins", vec!["*"])?;

        let config = config_builder.build()?;
        let app_config: Config = config.try_deserialize()?;

        Ok(app_config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        std::env::set_var("SENTINEL__SECURITY__SECRET_KEY", "test-secret");
        let config = Config::load().unwrap();
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.processing.worker_count, 4);
        std::env::remove_var("SENTINEL__SECURITY__SECRET_KEY");
    }
}
