#[derive(Debug, Clone)]
pub struct AppConfig {
    pub deribit: DeribitConfig,
    pub database: DatabaseConfig,
    pub scheduler_enabled: bool,
    pub scheduler: Option<SchedulerConfig>,
}

#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    pub cron_expression: String,
}

#[derive(Debug, Clone)]
pub struct DeribitConfig {
    pub url: String,
    pub client_id: String,
    pub client_secret: String,
}

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
}
