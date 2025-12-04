use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Click {
    pub id: i64,
    pub link_id: i64,
    pub ip_address: Option<String>,  // ✅ Простой String
    pub user_agent: Option<String>,
    pub referer: Option<String>,
    pub country: Option<String>,
    pub clicked_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LinkStats {
    pub link: super::Link,
    pub total_clicks: i32,
    pub recent_clicks: Vec<Click>,
}