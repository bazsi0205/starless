use std::net::SocketAddr;

use axum::{extract::Path, http::StatusCode, routing::get, Json, Router};
use serde::Serialize;
use starless_core::{
    find_news_by_slug, news_catalog, target_build_info, BuildInfo, NewsCatalog, NewsItem,
};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: &'static str,
    version: &'static str,
}

#[derive(Serialize)]
struct ApiError {
    error: &'static str,
    slug: String,
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: "starless-api",
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn meta() -> Json<BuildInfo> {
    Json(target_build_info())
}

async fn builds() -> Json<Vec<BuildInfo>> {
    Json(vec![target_build_info()])
}

/// `GET /api/v1/news` – the bilingual news catalog from `web/content/news.json`.
async fn news() -> Json<&'static NewsCatalog> {
    Json(news_catalog())
}

/// `GET /api/v1/news/{slug}` – one post, looked up by its Hungarian or English slug.
async fn news_item(
    Path(slug): Path<String>,
) -> Result<Json<&'static NewsItem>, (StatusCode, Json<ApiError>)> {
    find_news_by_slug(&slug).map(Json).ok_or((
        StatusCode::NOT_FOUND,
        Json(ApiError {
            error: "A keresett hír nem található.",
            slug,
        }),
    ))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "starless_api=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/v1/meta", get(meta))
        .route("/api/v1/builds", get(builds))
        .route("/api/v1/news", get(news))
        .route("/api/v1/news/{slug}", get(news_item))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("nem sikerült a 8080-as portra kötni");
    tracing::info!("starless-api fut: http://{addr}");

    axum::serve(listener, app).await.expect("szerverhiba");
}
