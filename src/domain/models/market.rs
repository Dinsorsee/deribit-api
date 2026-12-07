#[derive(Clone, Copy)]
pub enum CurrencyPair {
    BtcUsdt,
}

impl CurrencyPair {
    pub fn as_api_str(&self) -> &'static str {
        match self {
            CurrencyPair::BtcUsdt => "btc_usdt",
        }
    }

    pub fn instrument_name(&self) -> &'static str {
        match self {
            CurrencyPair::BtcUsdt => "BTC_USDT",
        }
    }
}

pub struct IndexPrice {
    pair: CurrencyPair,
    price: f64,
    estimated_delivery_price: f64,
}

impl IndexPrice {
    pub fn new(pair: CurrencyPair, price: f64, estimated_delivery_price: f64) -> Self {
        Self {
            pair,
            price,
            estimated_delivery_price,
        }
    }

    pub fn pair(&self) -> &CurrencyPair {
        &self.pair
    }

    pub fn price(&self) -> f64 {
        self.price
    }

    pub fn estimated_delivery_price(&self) -> f64 {
        self.estimated_delivery_price
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn btc_usdt_maps_to_api_and_instrument_strings() {
        assert_eq!(CurrencyPair::BtcUsdt.as_api_str(), "btc_usdt");
        assert_eq!(CurrencyPair::BtcUsdt.instrument_name(), "BTC_USDT");
    }

    #[test]
    fn index_price_stores_fields() {
        let price = IndexPrice::new(CurrencyPair::BtcUsdt, 60_000.0, 59_990.0);

        assert_eq!(price.pair().as_api_str(), "btc_usdt");
        assert_eq!(price.price(), 60_000.0);
        assert_eq!(price.estimated_delivery_price(), 59_990.0);
    }
}
