use rust_decimal::{prelude::ToPrimitive, Decimal};
use tracing::info;

use crate::domain::error::DomainError;
use crate::domain::models::market::CurrencyPair;
use crate::domain::models::order::{Order, OrderResult};
use crate::domain::ports::exchange::ExchangePort;
use crate::domain::ports::order_repository::OrderRepository;

pub struct DcaConfig {
    pub currency: String,
    pub spend_per_cycle_usdt: f64,
}

pub struct DcaService<E: ExchangePort, R: OrderRepository> {
    pub exchange: E,
    pub repository: R,
    pub config: DcaConfig,
}

impl<E: ExchangePort, R: OrderRepository> DcaService<E, R> {
    pub fn new(exchange: E, repository: R, config: DcaConfig) -> Self {
        Self {
            exchange,
            repository,
            config,
        }
    }

    pub async fn execute_cycle(&self) -> Result<OrderResult, DomainError> {
        let pair = CurrencyPair::BtcUsdt;

        let price = self.exchange.get_index_price(pair).await?;
        info!(
            "Current {} index price: {}",
            pair.as_api_str(),
            price.price()
        );

        let summary = self
            .exchange
            .get_account_summary(&self.config.currency)
            .await?;

        if summary.available_funds() < self.config.spend_per_cycle_usdt {
            return Err(DomainError::InsufficientFunds {
                available: summary.available_funds(),
                required: self.config.spend_per_cycle_usdt,
            });
        }

        if !price.price().is_finite() || price.price() <= 0.0 {
            return Err(DomainError::ExchangeUnavailable {
                message: "Invalid BTC/USDT index price".to_owned(),
            });
        }
        let minimum_btc = self.exchange.get_min_trade_amount(pair).await?;
        let amount_btc =
            order_amount_btc(self.config.spend_per_cycle_usdt, price.price(), minimum_btc)?;
        let order = Order::new_market_buy(pair.instrument_name(), amount_btc)?;

        let result = self.exchange.place_order(&order).await?;
        self.repository.save(&result).await?;

        Ok(result)
    }
}

fn order_amount_btc(
    budget_usdt: f64,
    price_usdt: f64,
    minimum_btc: f64,
) -> Result<f64, DomainError> {
    let decimal = |value: f64| {
        Decimal::from_str_exact(&value.to_string()).map_err(|_| DomainError::InvalidOrderAmount)
    };
    let budget = decimal(budget_usdt)?;
    let price = decimal(price_usdt)?;
    let increment = decimal(minimum_btc)?;
    let cost_per_increment = price
        .checked_mul(increment)
        .filter(|cost| *cost > Decimal::ZERO)
        .ok_or(DomainError::InvalidOrderAmount)?;
    if budget < cost_per_increment {
        return Err(DomainError::OrderBelowMinimum { minimum_btc });
    }

    let remainder_usdt = budget % cost_per_increment;
    let amount = (budget - remainder_usdt)
        .checked_div(price)
        .ok_or(DomainError::InvalidOrderAmount)?;
    amount.to_f64().ok_or(DomainError::InvalidOrderAmount)
}
