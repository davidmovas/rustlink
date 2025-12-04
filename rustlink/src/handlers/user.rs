use crate::error::AppError;
use crate::models::{CreateUserRequest, CreateUserResponse, User};
use axum::{extract::State, Json};
use sqlx::PgPool;
use std::sync::Arc;

// Генерация API ключа
fn generate_api_key() -> String {
    use rand::Rng;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                            abcdefghijklmnopqrstuvwxyz\
                            0123456789";
    let mut rng = rand::thread_rng();

    (0..64)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

pub async fn create_user(
    State(pool): State<Arc<PgPool>>,
    Json(request): Json<CreateUserRequest>,
) -> Result<Json<CreateUserResponse>, AppError> {
    let api_key = generate_api_key();

    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (email, api_key) VALUES ($1, $2)
         RETURNING id, email, api_key, created_at"
    )
        .bind(&request.email)
        .bind(&api_key)
        .fetch_one(pool.as_ref())
        .await?;

    Ok(Json(CreateUserResponse {
        email: user.email,
        api_key: user.api_key,
    }))
}