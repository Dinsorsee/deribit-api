#[derive(Debug, serde::Deserialize)]
pub struct RawBuyResponse {
    pub order: RawOrderDetail,
    pub trades: Vec<RawTradeDetail>,
}

#[derive(Debug, serde::Deserialize)]
pub struct RawOrderDetail {
    pub order_id: String,
    pub instrument_name: String,
    pub amount: f64,
    pub filled_amount: f64,
    pub average_price: f64,
    pub order_state: String,
    pub order_type: String,
    pub direction: String,
    pub creation_timestamp: i64,
}

#[derive(Debug, serde::Deserialize)]
pub struct RawTradeDetail {
    pub trade_id: String,
    pub instrument_name: String,
    pub amount: f64,
    pub price: f64,
    pub direction: String,
    pub timestamp: i64,
}
