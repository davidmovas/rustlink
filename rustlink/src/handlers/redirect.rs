use crate::error::AppError;
use crate::services::{extract_ip_from_headers, GeoIpService, LinkService};
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{IntoResponse, Redirect},
    Extension,
};
use std::sync::Arc;

pub async fn redirect_to_url(
    State(service): State<Arc<LinkService>>,
    Extension(geoip): Extension<Arc<GeoIpService>>,
    Path(short_code): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    // Получаем оригинальный URL
    let original_url = service.get_original_url(&short_code).await?;

    // Собираем информацию о клике
    let ip = extract_ip_from_headers(&headers);

    tracing::info!("IP extracted: {:?}", ip);  // ✅ Логируем IP

    // Определяем страну по IP
    let country = ip
        .as_ref()
        .and_then(|ip_str| {
            let c = geoip.get_country_code(ip_str);
            tracing::info!("Country for IP {}: {:?}", ip_str, c);  // ✅ Логируем страну
            c
        });

    let user_agent = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let referer = headers
        .get("referer")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    tracing::info!("Recording click: ip={:?}, country={:?}", ip, country);  // ✅ Логируем

    // Записываем клик (НЕ в фоне для отладки!)
    if let Err(e) = service
        .record_click(&short_code, ip, user_agent, referer, country)
        .await
    {
        tracing::error!("Failed to record click: {:?}", e);  // ✅ Логируем ошибки
    }

    // Редирект
    Ok(Redirect::to(&original_url))
}