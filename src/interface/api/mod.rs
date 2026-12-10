pub mod dto;
pub mod handlers;
pub mod router;

use std::sync::Arc;

use crate::domain::ports::order_repository::OrderRepository;

#[derive(Clone)]
pub struct AppState {
    pub order_repo: Arc<dyn OrderRepository>,
}
