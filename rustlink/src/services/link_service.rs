use crate::error::AppError;
use crate::models::{CreateLinkRequest, CreateLinkResponse, Link, LinkStats, Click};
use crate::services::id_generator::{generate_short_code, validate_custom_alias};
use chrono::{Duration, Utc};
use redis::AsyncCommands;
use sqlx::PgPool;

const SHORT_CODE_LENGTH: usize = 7;
const CACHE_TTL: u64 = 3600; // 1 час

pub struct LinkService {
    pool: PgPool,
    redis: redis::aio::ConnectionManager,
}

impl LinkService {
    pub fn new(pool: PgPool, redis: redis::aio::ConnectionManager) -> Self {
        Self { pool, redis }
    }

    pub async fn create_link(
        &self,
        request: CreateLinkRequest,
        base_url: &str,
    ) -> Result<CreateLinkResponse, AppError> {
        // Сохраняем флаг до того, как используем alias
        let is_custom_alias = request.custom_alias.is_some();  // ✅ Сохраняем флаг

        // Определяем short_code
        let short_code = match request.custom_alias {
            Some(alias) => {
                validate_custom_alias(&alias)
                    .map_err(|e| AppError::InvalidInput(e))?;

                // Проверяем что алиас не занят
                if self.check_code_exists(&alias).await? {
                    return Err(AppError::InvalidInput("Alias already taken".to_string()));
                }

                alias
            }
            None => {
                // Генерируем уникальный код
                let mut code = generate_short_code(SHORT_CODE_LENGTH);
                while self.check_code_exists(&code).await? {
                    code = generate_short_code(SHORT_CODE_LENGTH);
                }
                code
            }
        };

        // Считаем expires_at
        let expires_at = request.expires_in_days.map(|days| {
            Utc::now() + Duration::days(days)
        });

        // Создаём запись в БД
        let link = sqlx::query_as::<_, Link>(
            r#"
        INSERT INTO links (original_url, short_code, custom_alias, expires_at)
        VALUES ($1, $2, $3, $4)
        RETURNING id, original_url, short_code, custom_alias, clicks_count, created_at, expires_at, user_id
        "#
        )
            .bind(&request.url)
            .bind(&short_code)
            .bind(is_custom_alias)  // ✅ Используем сохранённый флаг
            .bind(expires_at)
            .fetch_one(&self.pool)
            .await?;

        // Кешируем в Redis
        let cache_key = format!("link:{}", short_code);
        let _: () = self.redis.clone().set_ex(
            &cache_key,
            &request.url,
            CACHE_TTL,
        ).await?;

        Ok(CreateLinkResponse {
            short_code: link.short_code.clone(),
            short_url: format!("{}/{}", base_url, link.short_code),
            original_url: link.original_url,
            expires_at: link.expires_at,
        })
    }

    pub async fn get_original_url(&self, short_code: &str) -> Result<String, AppError> {
        let cache_key = format!("link:{}", short_code);

        // Пробуем из кеша
        let cached: Option<String> = self.redis.clone().get(&cache_key).await?;

        if let Some(url) = cached {
            return Ok(url);
        }

        // Из БД
        let link = sqlx::query_as::<_, Link>(
            "SELECT id, original_url, short_code, custom_alias, clicks_count, created_at, expires_at, user_id
             FROM links WHERE short_code = $1"
        )
            .bind(short_code)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::NotFound)?;

        // Проверяем не истекла ли ссылка
        if let Some(expires_at) = link.expires_at {
            if Utc::now() > expires_at {
                return Err(AppError::NotFound);
            }
        }

        // Кешируем
        let _: () = self.redis.clone().set_ex(
            &cache_key,
            &link.original_url,
            CACHE_TTL,
        ).await?;

        Ok(link.original_url)
    }

    pub async fn record_click(
        &self,
        short_code: &str,
        ip: Option<String>,
        user_agent: Option<String>,
        referer: Option<String>,
        country: Option<String>,
    ) -> Result<(), AppError> {
        // Получаем link_id
        let link = sqlx::query_as::<_, Link>(
            "SELECT id, original_url, short_code, custom_alias, clicks_count, created_at, expires_at, user_id
         FROM links WHERE short_code = $1"
        )
            .bind(short_code)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::NotFound)?;

        // Записываем клик с явным кастом для INET
        sqlx::query(
            "INSERT INTO clicks (link_id, ip_address, user_agent, referer, country)
         VALUES ($1, $2::inet, $3, $4, $5)"  // ✅ Добавили ::inet каст
        )
            .bind(link.id)
            .bind(ip)
            .bind(user_agent)
            .bind(referer)
            .bind(country)
            .execute(&self.pool)
            .await?;

        // Увеличиваем счётчик
        sqlx::query("UPDATE links SET clicks_count = clicks_count + 1 WHERE id = $1")
            .bind(link.id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn get_stats(&self, short_code: &str) -> Result<LinkStats, AppError> {
        // Получаем ссылку
        let link = sqlx::query_as::<_, Link>(
            "SELECT id, original_url, short_code, custom_alias, clicks_count, created_at, expires_at, user_id
             FROM links WHERE short_code = $1"
        )
            .bind(short_code)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::NotFound)?;

        // Получаем последние 10 кликов
        let recent_clicks = sqlx::query_as::<_, Click>(
            "SELECT id, link_id, ip_address, user_agent, referer, country, clicked_at
             FROM clicks
             WHERE link_id = $1
             ORDER BY clicked_at DESC
             LIMIT 10"
        )
            .bind(link.id)
            .fetch_all(&self.pool)
            .await?;

        Ok(LinkStats {
            total_clicks: link.clicks_count,
            link,
            recent_clicks,
        })
    }

    async fn check_code_exists(&self, code: &str) -> Result<bool, AppError> {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM links WHERE short_code = $1)"
        )
            .bind(code)
            .fetch_one(&self.pool)
            .await?;

        Ok(exists)
    }
}