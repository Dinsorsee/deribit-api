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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use mockall::predicate::eq;
    use uuid::Uuid;

    use crate::domain::models::account::AccountSummary;
    use crate::domain::models::market::IndexPrice;
    use crate::domain::models::order::{OrderSide, OrderState};
    use crate::domain::ports::exchange::MockExchangePort;
    use crate::domain::ports::order_repository::MockOrderRepository;

    #[test]
    fn rounds_logged_btc_amount_down_to_testnet_increment() {
        let amount = order_amount_btc(100.0, 46565.2288, 0.0001)
            .expect("the budget buys at least the minimum order amount");

        assert_eq!(amount, 0.0021);
    }

    #[test]
    fn preserves_an_exact_multiple() {
        let amount = order_amount_btc(100.0, 50_000.0, 0.0001)
            .expect("the budget buys an exact multiple of the minimum");

        assert_eq!(amount, 0.002);
    }

    #[test]
    fn rejects_a_budget_just_below_the_minimum_cost() {
        let result = order_amount_btc(5.0, 50_000.00000000001, 0.0001);

        assert!(matches!(
            result,
            Err(DomainError::OrderBelowMinimum { minimum_btc }) if minimum_btc == 0.0001
        ));
    }

    fn test_config() -> DcaConfig {
        DcaConfig {
            currency: "USDT".to_owned(),
            spend_per_cycle_usdt: 100.0,
        }
    }

    #[tokio::test]
    async fn execute_cycle_places_and_saves_order_when_funds_are_sufficient() {
        let mut exchange = MockExchangePort::new();
        exchange
            .expect_get_index_price()
            .times(1)
            .returning(|pair| Ok(IndexPrice::new(pair, 60_000.0, 60_000.0)));
        exchange
            .expect_get_account_summary()
            .with(eq("USDT"))
            .times(1)
            .returning(|_| Ok(AccountSummary::new("USDT".to_owned(), 500.0, 500.0, 500.0)));
        exchange
            .expect_get_min_trade_amount()
            .times(1)
            .returning(|_| Ok(0.0001));
        exchange
            .expect_place_order()
            .withf(|order| {
                order.instrument_name() == "BTC_USDT"
                    && order.amount() == 0.0016
                    && order.side() == OrderSide::Buy
            })
            .times(1)
            .returning(|order| {
                Ok(OrderResult {
                    order_id: "TEST-1".to_owned(),
                    instrument_name: order.instrument_name().to_owned(),
                    direction: order.side(),
                    state: OrderState::Filled,
                    amount: order.amount(),
                    filled_amount: order.amount(),
                    average_price: 60_000.0,
                    executed_at: Utc::now(),
                })
            });

        let mut repository = MockOrderRepository::new();
        repository
            .expect_save()
            .withf(|result| result.order_id == "TEST-1")
            .times(1)
            .returning(|_| Ok(Uuid::new_v4()));

        let service = DcaService::new(exchange, repository, test_config());
        let result = service.execute_cycle().await;

        assert!(matches!(result, Ok(order) if order.order_id == "TEST-1"));
    }

    #[tokio::test]
    async fn execute_cycle_rejects_insufficient_funds_before_placing_order() {
        let mut exchange = MockExchangePort::new();
        exchange
            .expect_get_index_price()
            .times(1)
            .returning(|pair| Ok(IndexPrice::new(pair, 60_000.0, 60_000.0)));
        exchange
            .expect_get_account_summary()
            .with(eq("USDT"))
            .times(1)
            .returning(|_| Ok(AccountSummary::new("USDT".to_owned(), 10.0, 10.0, 10.0)));

        let service = DcaService::new(exchange, MockOrderRepository::new(), test_config());
        let result = service.execute_cycle().await;

        assert!(matches!(
            result,
            Err(DomainError::InsufficientFunds { available, required })
                if available == 10.0 && required == 100.0
        ));
    }
}
