use crate::error::AppError;
use crate::models::CreateLinkRequest;
use crate::services::LinkService;
use axum::{extract::State, Extension, Json};
use std::sync::Arc;
use crate::middleware::auth::AuthenticatedUser;

pub async fn shorten_url(
    State(service): State<Arc<LinkService>>,
    Extension(auth_user): Extension<AuthenticatedUser>,
    Json(request): Json<CreateLinkRequest>,
) -> Result<Json<crate::models::CreateLinkResponse>, AppError> {
    let base_url = "http://localhost:8090";
    let response = service.create_link(request, base_url).await?;
    Ok(Json(response))
}