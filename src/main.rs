use anyhow::Result;
use deribit_api::application::dca_service::{DcaConfig, DcaService};
use deribit_api::config::loader;
use deribit_api::infrastructure::db::noop_order_repository::NoopOrderRepository;
use deribit_api::infrastructure::deribit::client::DeribitClient;
use tracing::{error, info};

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

    let service = DcaService::new(
        client,
        NoopOrderRepository,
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
