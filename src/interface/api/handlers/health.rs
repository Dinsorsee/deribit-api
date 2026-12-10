use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthDto {
    pub status: &'static str,
    pub version: &'static str,
}

pub async fn health_handler() -> Json<HealthDto> {
    Json(HealthDto {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}
