use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::error::DomainError;
use crate::domain::models::order::{OrderResult, OrderSide, OrderState};
use crate::domain::ports::order_repository::OrderRepository;

pub struct PostgresOrderRepository {
    pool: PgPool,
}

impl PostgresOrderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn db_error(e: sqlx::Error) -> DomainError {
    DomainError::DatabaseError {
        message: e.to_string(),
    }
}

fn to_decimal(value: f64, field: &str) -> Result<Decimal, DomainError> {
    Decimal::from_f64(value).ok_or_else(|| DomainError::DatabaseError {
        message: format!("{field} is not a finite number: {value}"),
    })
}

struct OrderRow {
    order_id: String,
    instrument: String,
    direction: String,
    state: String,
    amount: Decimal,
    filled_amount: Decimal,
    average_price: Decimal,
    executed_at: DateTime<Utc>,
}

impl OrderRow {
    fn into_domain(self) -> Result<OrderResult, DomainError> {
        let direction = match self.direction.as_str() {
            "buy" => OrderSide::Buy,
            "sell" => OrderSide::Sell,
            other => {
                return Err(DomainError::DatabaseError {
                    message: format!("unknown direction stored in db: {other}"),
                })
            }
        };

        let state = OrderState::parse(&self.state).ok_or_else(|| DomainError::DatabaseError {
            message: "Unknown order state stored in database".to_owned(),
        })?;

        Ok(OrderResult {
            order_id: self.order_id,
            instrument_name: self.instrument,
            direction,
            state,
            amount: self.amount.to_f64().unwrap_or_default(),
            filled_amount: self.filled_amount.to_f64().unwrap_or_default(),
            average_price: self.average_price.to_f64().unwrap_or_default(),
            executed_at: self.executed_at,
        })
    }
}

#[async_trait]
impl OrderRepository for PostgresOrderRepository {
    async fn save(&self, order: &OrderResult) -> Result<Uuid, DomainError> {
        let row = sqlx::query!(
            r#"
            INSERT INTO orders
                (order_id, instrument, direction, state, amount, filled_amount, average_price, executed_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id
            "#,
            order.order_id,
            order.instrument_name,
            order.direction.as_str(),
            order.state.as_str(),
            to_decimal(order.amount, "amount")?,
            to_decimal(order.filled_amount, "filled_amount")?,
            to_decimal(order.average_price, "average_price")?,
            order.executed_at,
        ).fetch_one(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(row.id)
    }

    async fn find_all(&self) -> Result<Vec<OrderResult>, DomainError> {
        let rows = sqlx::query_as!(
            OrderRow,
            r#"
            SELECT order_id, instrument, direction, state, amount, filled_amount, average_price, executed_at
            FROM orders
            ORDER BY executed_at DESC
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| {
            let kind = match &error {
                sqlx::Error::PoolTimedOut => "pool_timeout",
                sqlx::Error::PoolClosed => "pool_closed",
                sqlx::Error::Io(_) => "io_error",
                sqlx::Error::Database(_) => "database_error",
                sqlx::Error::ColumnDecode { .. } | sqlx::Error::Decode(_) => "decode_error",
                _ => "other_sqlx_error",
            };
            tracing::error!(db_error = kind, "failed to fetch orders");
            db_error(error)
        })?;

        rows.into_iter()
            .map(|row| {
                row.into_domain().inspect_err(|_| {
                    tracing::error!(db_error = "invalid_order_data", "failed to read order");
                })
            })
            .collect()
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<OrderResult>, DomainError> {
        let row = sqlx::query_as!(
            OrderRow,
            r#"
            SELECT order_id, instrument, direction, state, amount, filled_amount, average_price, executed_at
            FROM orders
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        row.map(|row| row.into_domain()).transpose()
    }
}
