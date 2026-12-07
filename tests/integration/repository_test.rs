use anyhow::{Context, Result};
use chrono::{DateTime, TimeDelta};
use sqlx::PgPool;
use trading_api::domain::{
    models::order::{OrderResult, OrderSide, OrderState},
    ports::order_repository::OrderRepository,
};
use trading_api::infrastructure::db::order_repository::PostgresOrderRepository;
use uuid::Uuid;

fn sample_order(order_id: &str) -> OrderResult {
    OrderResult {
        order_id: order_id.to_owned(),
        instrument_name: "BTC_USDT".to_owned(),
        direction: OrderSide::Buy,
        state: OrderState::Cancelled,
        amount: 0.0021,
        filled_amount: 0.0012,
        average_price: 46_565.25,
        executed_at: DateTime::from_timestamp(1_735_689_600, 0).expect("valid fixture timestamp"),
    }
}

#[sqlx::test]
async fn save_and_find_by_id_returns_the_stored_order(pool: PgPool) -> Result<()> {
    let repository = PostgresOrderRepository::new(pool);
    let order = sample_order("TEST-1");

    let id = repository.save(&order).await?;
    let stored = repository
        .find_by_id(id)
        .await?
        .context("saved order should be found by its database UUID")?;

    assert_eq!(stored.order_id, order.order_id);
    assert_eq!(stored.instrument_name, order.instrument_name);
    assert_eq!(stored.direction, order.direction);
    assert!(matches!(stored.state, OrderState::Cancelled));
    assert_eq!(stored.amount, order.amount);
    assert_eq!(stored.filled_amount, order.filled_amount);
    assert_eq!(stored.average_price, order.average_price);
    assert_eq!(stored.executed_at, order.executed_at);
    Ok(())
}

#[sqlx::test]
async fn find_by_id_returns_none_for_a_missing_order(pool: PgPool) -> Result<()> {
    let repository = PostgresOrderRepository::new(pool);

    let order = repository.find_by_id(Uuid::nil()).await?;

    assert!(order.is_none());
    Ok(())
}

#[sqlx::test]
async fn find_all_returns_orders_by_execution_time_newest_first(pool: PgPool) -> Result<()> {
    // Given two orders inserted oldest first.
    let repository = PostgresOrderRepository::new(pool);
    let older = sample_order("TEST-OLDER");
    let mut newer = sample_order("TEST-NEWER");
    newer.executed_at = older.executed_at + TimeDelta::seconds(1);
    repository.save(&older).await?;
    repository.save(&newer).await?;

    // When all orders are listed.
    let orders = repository.find_all().await?;

    // Then execution time determines the order of the results.
    let ids: Vec<_> = orders.iter().map(|order| order.order_id.as_str()).collect();
    assert_eq!(ids, ["TEST-NEWER", "TEST-OLDER"]);
    Ok(())
}
