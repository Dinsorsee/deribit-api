use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::error::DomainError;
use crate::domain::models::order::OrderResult;

// async-trait adds #[must_use] to methods returning futures, which are already must-use.
#[allow(clippy::double_must_use)]
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait OrderRepository: Send + Sync {
    async fn save(&self, order: &OrderResult) -> Result<Uuid, DomainError>;
    async fn find_all(&self) -> Result<Vec<OrderResult>, DomainError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<OrderResult>, DomainError>;
}
