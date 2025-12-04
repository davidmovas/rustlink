use crate::models::User;
use axum::{
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AuthenticatedUser {
    pub user: User,
}

// Middleware для проверки API ключа
pub async fn auth_middleware(
    State(pool): State<Arc<PgPool>>,
    headers: HeaderMap,
    mut req: Request<Body>,  // ✅ Добавили <Body>
    next: Next,
) -> Result<Response, Response> {  // ✅ Изменили тип возврата
    // Получаем API ключ из заголовка
    let api_key = headers
        .get("X-API-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Missing API key"})),
            ).into_response()  // ✅ Добавили .into_response()
        })?;

    // Проверяем ключ в БД
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, api_key, created_at FROM users WHERE api_key = $1"
    )
        .bind(api_key)
        .fetch_optional(pool.as_ref())
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            ).into_response()  // ✅ Добавили .into_response()
        })?
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Invalid API key"})),
            ).into_response()  // ✅ Добавили .into_response()
        })?;

    // Добавляем пользователя в extensions
    req.extensions_mut().insert(AuthenticatedUser { user });

    Ok(next.run(req).await)
}