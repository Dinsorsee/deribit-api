use async_trait::async_trait;
use tracing::info;
use uuid::Uuid;

use crate::domain::error::DomainError;
use crate::domain::models::order::OrderResult;
use crate::domain::ports::order_repository::OrderRepository;

pub struct NoopOrderRepository;

#[async_trait]
impl OrderRepository for NoopOrderRepository {
    async fn save(&self, order: &OrderResult) -> Result<Uuid, DomainError> {
        info!(
            order_id = %order.order_id,
            "NoopOrderRepository: order not persisted"
        );
        Ok(Uuid::new_v4())
    }

    async fn find_all(&self) -> Result<Vec<OrderResult>, DomainError> {
        Ok(Vec::new())
    }

    async fn find_by_id(&self, _id: Uuid) -> Result<Option<OrderResult>, DomainError> {
        Ok(None)
    }
}
