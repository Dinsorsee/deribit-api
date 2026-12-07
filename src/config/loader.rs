use super::model::{AppConfig, DatabaseConfig, DeribitConfig};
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

    Ok(AppConfig { deribit, database })
}
