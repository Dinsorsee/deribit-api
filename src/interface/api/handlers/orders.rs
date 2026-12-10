use axum::{extract::State, http::StatusCode, Json};

use crate::interface::api::dto::OrderDto;
use crate::interface::api::AppState;

pub async fn list_orders_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<OrderDto>>, StatusCode> {
    let orders = state.order_repo.find_all().await.map_err(|_| {
        tracing::error!("failed to fetch orders");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(orders.iter().map(OrderDto::from).collect()))
}
