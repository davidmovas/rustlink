mod cache;
mod config;
mod database;
mod error;
mod handlers;
mod middleware;
mod models;
mod services;

use axum::{
    middleware as axum_middleware,
    routing::{get, post},
    Extension,
    Router,
};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rustlink=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    dotenvy::dotenv().ok();

    let config = config::Config::from_env().expect("Failed to load configuration");

    tracing::info!("Starting server on {}", config.server_addr());

    let pool = database::create_pool(&config.database_url)
        .await
        .expect("Failed to connect to database");

    tracing::info!("Connected to database");

    let redis = cache::create_redis_client(&config.redis_url)
        .await
        .expect("Failed to connect to Redis");

    tracing::info!("Connected to Redis");

    // ✅ Инициализируем GeoIP
    let geoip = Arc::new(
        services::GeoIpService::new(&config.geoip_db_path)  // ✅ Используем из config
            .expect("Failed to load GeoIP database")
    );

    tracing::info!("GeoIP database loaded");

    let link_service = Arc::new(services::LinkService::new(pool.clone(), redis));

    let protected_routes = Router::new()
        .route("/api/shorten", post(handlers::shorten::shorten_url))
        .layer(axum_middleware::from_fn_with_state(
            Arc::new(pool.clone()),
            middleware::auth::auth_middleware,
        ))
        .with_state(link_service.clone());

    let public_routes = Router::new()
        .route("/api/users", post(handlers::user::create_user))
        .with_state(Arc::new(pool.clone()));

    let link_routes = Router::new()
        .route("/:code", get(handlers::redirect::redirect_to_url))
        .route("/api/stats/:code", get(handlers::stats::get_link_stats))
        .layer(Extension(geoip))  // ✅ Добавили GeoIP как Extension
        .with_state(link_service);

    let app = Router::new()
        .merge(protected_routes)
        .merge(public_routes)
        .merge(link_routes)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(&config.server_addr())
        .await
        .expect("Failed to bind");

    tracing::info!("Server listening on {}", config.server_addr());

    axum::serve(listener, app).await.expect("Server error");
}