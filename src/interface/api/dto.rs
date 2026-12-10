use serde::Serialize;

use crate::domain::models::order::OrderResult;

#[derive(Serialize)]
pub struct OrderDto {
    pub order_id: String,
    pub instrument: String,
    pub filled_amount: f64,
    pub average_price: f64,
    pub executed_at: String,
}

impl From<&OrderResult> for OrderDto {
    fn from(order: &OrderResult) -> Self {
        Self {
            order_id: order.order_id.clone(),
            instrument: order.instrument_name.clone(),
            filled_amount: order.filled_amount,
            average_price: order.average_price,
            executed_at: order.executed_at.to_rfc3339(),
        }
    }
}
