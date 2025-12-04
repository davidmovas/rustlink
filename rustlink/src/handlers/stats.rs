use crate::error::AppError;
use crate::models::LinkStats;
use crate::services::LinkService;
use axum::{extract::{Path, State}, Json};
use std::sync::Arc;

pub async fn get_link_stats(
    State(service): State<Arc<LinkService>>,
    Path(short_code): Path<String>,
) -> Result<Json<LinkStats>, AppError> {
    let stats = service.get_stats(&short_code).await?;
    Ok(Json(stats))
}