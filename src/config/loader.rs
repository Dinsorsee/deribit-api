use super::model::{AppConfig, DatabaseConfig, DeribitConfig, SchedulerConfig};
use anyhow::{Context, Result};
use dotenvy::dotenv;
use std::env;

pub fn load() -> Result<AppConfig> {
    dotenv().ok();

    let deribit = DeribitConfig {
        url: env::var("URL").expect("missing required env variable: URL"),
        client_id: env::var("CLIENT_ID").expect("missing required env variable: CLIENT_ID"),
        client_secret: env::var("CLIENT_SECRET")
            .expect("missing required env variable: CLIENT_SECRET"),
    };

    let database = DatabaseConfig {
        url: env::var("DATABASE_URL").context("Failed to read DATABASE_URL")?,
    };

    let scheduler_enabled = match env::var("DCA_SCHEDULER_ENABLED") {
        Ok(value) => value
            .parse::<bool>()
            .context("DCA_SCHEDULER_ENABLED must be true or false")?,
        Err(env::VarError::NotPresent) => true,
        Err(e) => return Err(e).context("Failed to read DCA_SCHEDULER_ENABLED"),
    };

    let scheduler = match env::var("SCHEDULER_CRON_EXPRESSION") {
        Ok(cron_expression) => Some(SchedulerConfig { cron_expression }),
        Err(env::VarError::NotPresent) => None,
        Err(e) => return Err(e).context("Failed to read SCHEDULER_CRON_EXPRESSION"),
    };

    Ok(AppConfig {
        deribit,
        database,
        scheduler_enabled,
        scheduler,
    })
}
