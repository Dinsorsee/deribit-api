use chrono::{DateTime, Utc};

use crate::domain::error::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderSide {
    Buy,
    Sell,
}

impl OrderSide {
    pub fn as_str(&self) -> &'static str {
        match self {
            OrderSide::Buy => "buy",
            OrderSide::Sell => "sell",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OrderType {
    Market,
    Limit { price: f64 },
}

#[derive(Debug, Clone)]
pub struct Order {
    instrument_name: String,
    amount: f64,
    side: OrderSide,
    order_type: OrderType,
}

impl Order {
    pub fn new_market_buy(
        instrument_name: impl Into<String>,
        amount: f64,
    ) -> Result<Self, DomainError> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err(DomainError::InvalidOrderAmount);
        }

        Ok(Self {
            instrument_name: instrument_name.into(),
            amount,
            side: OrderSide::Buy,
            order_type: OrderType::Market,
        })
    }

    pub fn instrument_name(&self) -> &str {
        &self.instrument_name
    }

    pub fn amount(&self) -> f64 {
        self.amount
    }

    pub fn side(&self) -> OrderSide {
        self.side
    }

    pub fn order_type(&self) -> OrderType {
        self.order_type
    }
}

#[derive(Debug, Clone)]
pub enum OrderState {
    Open,
    Filled,
    Rejected,
    Cancelled,
    Untriggered,
}

impl OrderState {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "open" => Some(Self::Open),
            "filled" => Some(Self::Filled),
            "rejected" => Some(Self::Rejected),
            "cancelled" => Some(Self::Cancelled),
            "untriggered" => Some(Self::Untriggered),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Filled => "filled",
            Self::Rejected => "rejected",
            Self::Cancelled => "cancelled",
            Self::Untriggered => "untriggered",
        }
    }
}

#[derive(Debug, Clone)]
pub struct OrderResult {
    pub order_id: String,
    pub instrument_name: String,
    pub direction: OrderSide,
    pub state: OrderState,
    pub amount: f64,
    pub filled_amount: f64,
    pub average_price: f64,
    pub executed_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_market_buy_sets_order_fields() {
        let order = Order::new_market_buy("BTC_USDT", 0.0021)
            .expect("a finite positive amount should be accepted");

        assert_eq!(order.instrument_name(), "BTC_USDT");
        assert_eq!(order.amount(), 0.0021);
        assert_eq!(order.side(), OrderSide::Buy);
        assert_eq!(order.order_type(), OrderType::Market);
    }

    #[test]
    fn new_market_buy_rejects_nonpositive_and_nonfinite_amounts() {
        for amount in [0.0, -0.0001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let result = Order::new_market_buy("BTC_USDT", amount);

            assert!(
                matches!(result, Err(DomainError::InvalidOrderAmount)),
                "unexpected result for {amount}: {result:?}"
            );
        }
    }

    #[test]
    fn order_state_round_trips_supported_values() {
        for value in ["open", "filled", "rejected", "cancelled", "untriggered"] {
            assert_eq!(
                OrderState::parse(value).map(|state| state.as_str()),
                Some(value)
            );
        }
    }

    #[test]
    fn order_state_rejects_unknown_value() {
        assert!(OrderState::parse("unknown").is_none());
    }
}
