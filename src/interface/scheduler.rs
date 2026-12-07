use std::sync::Arc;

use anyhow::Context;
use tokio::sync::Mutex;
use tokio_cron_scheduler::{Job, JobScheduler};

use crate::application::dca_service::DcaService;
use crate::domain::ports::exchange::ExchangePort;
use crate::domain::ports::order_repository::OrderRepository;

pub async fn start<E, R>(
    service: Arc<DcaService<E, R>>,
    cron_expression: &str,
) -> anyhow::Result<()>
where
    E: ExchangePort + 'static,
    R: OrderRepository + 'static,
{
    let cycle_lock = Arc::new(Mutex::new(()));

    let job = Job::new_async(cron_expression, move |_uuid, _lock| {
        let svc = Arc::clone(&service);
        let cycle_lock = Arc::clone(&cycle_lock);
        Box::pin(async move {
            let Ok(_cycle_guard) = cycle_lock.try_lock() else {
                tracing::warn!("Skipping scheduled DCA cycle while a previous cycle is running");
                return;
            };

            match svc.execute_cycle().await {
                Ok(result) => tracing::info!(order_id = %result.order_id, "DCA cycle complete"),
                Err(e) => tracing::error!(error = %e, "DCA cycle failed"),
            }
        })
    })
    .context("Invalid SCHEDULER_CRON_EXPRESSION")?;

    let mut scheduler = JobScheduler::new().await?;
    scheduler.add(job).await?;
    scheduler.start().await?;

    tracing::info!("Scheduler running. Press Ctrl+C to stop.");
    tokio::signal::ctrl_c().await?;
    scheduler.shutdown().await?;

    Ok(())
}
