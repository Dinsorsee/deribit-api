use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use std::sync::Arc;
use tracing::{error, info};
use trading_api::application::dca_service::{DcaConfig, DcaService};
use trading_api::config::loader;
use trading_api::infrastructure::db::order_repository::PostgresOrderRepository;
use trading_api::infrastructure::deribit::client::DeribitClient;
use trading_api::interface;

#[derive(Parser)]
#[command(name = "trading-api")]
struct Cli {
    #[arg(long, default_value = "once")]
    mode: Mode,
}

#[derive(Clone, ValueEnum)]
enum Mode {
    /// Start the HTTP API and schedule DCA when enabled
    Serve,
    /// Execute one DCA cycle and exit (used by Kubernetes CronJob)
    Once,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    let cli = Cli::parse();
    let app_config = match loader::load() {
        Ok(env) => env,
        Err(e) => {
            error!("Failed to load ENV: {}", e);
            std::process::exit(1)
        }
    };
    let cron_expression = match cli.mode {
        Mode::Serve if app_config.scheduler_enabled => Some(
            app_config
                .scheduler
                .context("Set SCHEDULER_CRON_EXPRESSION when the scheduler is enabled")?
                .cron_expression,
        ),
        _ => None,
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

    let service = Arc::new(DcaService::new(
        client,
        PostgresOrderRepository::new(pool.clone()),
        DcaConfig {
            currency: "USDT".to_string(),
            spend_per_cycle_usdt: 100.0,
        },
    ));

    match cli.mode {
        Mode::Serve => {
            let state = interface::api::AppState {
                order_repo: Arc::new(PostgresOrderRepository::new(pool)),
            };
            let app = interface::api::router::create(state);

            let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
            tracing::info!(port = 3000, "API listening");

            if let Some(expression) = cron_expression {
                tokio::select! {
                    res = axum::serve(listener, app) => res?,
                    res = interface::scheduler::start(service, &expression) => res?,
                }
            } else {
                info!("DCA scheduler disabled");
                axum::serve(listener, app).await?;
            }
        }
        Mode::Once => {
            let result = service.execute_cycle().await?;
            info!(
                order_id = %result.order_id,
                filled = result.filled_amount,
                avg_price = result.average_price,
                "DCA cycle complete"
            );
        }
    }

    Ok(())
}
