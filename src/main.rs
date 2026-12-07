use anyhow::{Context, Result};
use tracing::{error, info};
use trading_api::application::dca_service::{DcaConfig, DcaService};
use trading_api::config::loader;
use trading_api::infrastructure::db::order_repository::PostgresOrderRepository;
use trading_api::infrastructure::deribit::client::DeribitClient;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    let app_config = match loader::load() {
        Ok(env) => env,
        Err(e) => {
            error!("Failed to load ENV: {}", e);
            std::process::exit(1)
        }
    };
    info!("Loaded ENV config: success");

    let url = app_config.deribit.url;
    let client_id = app_config.deribit.client_id;
    let client_secret = app_config.deribit.client_secret;

    let client = DeribitClient::connect(&url, client_id, client_secret).await?;
    client.authenticate().await?;

    let pool = sqlx::PgPool::connect(&app_config.database.url)
        .await
        .context("Failed to connect to PostgreSQL")?;

    sqlx::migrate!().run(&pool).await?;

    let service = DcaService::new(
        client,
        PostgresOrderRepository::new(pool),
        DcaConfig {
            currency: "USDT".to_string(),
            spend_per_cycle_usdt: 100.0,
        },
    );

    let result = service.execute_cycle().await?;
    info!(
        order_id = %result.order_id,
        filled = result.filled_amount,
        avg_price = result.average_price,
        "DCA cycle complete"
    );

    Ok(())
}
