mod db;

use std::net::SocketAddr;
use std::path::PathBuf;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::Serialize;
use sqlx::sqlite::SqlitePool;
use starless_core::{BuildInfo, NewsCatalog, NewsItem};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
struct AppState {
    pool: SqlitePool,
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: &'static str,
    version: &'static str,
    database: bool,
}

#[derive(Serialize)]
struct ApiError {
    error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    slug: Option<String>,
}

type ApiResult<T> = Result<Json<T>, (StatusCode, Json<ApiError>)>;

fn api_error(
    status: StatusCode,
    message: impl Into<String>,
    slug: Option<String>,
) -> (StatusCode, Json<ApiError>) {
    (
        status,
        Json(ApiError {
            error: message.into(),
            slug,
        }),
    )
}

fn db_error(error: sqlx::Error) -> (StatusCode, Json<ApiError>) {
    tracing::error!(%error, "adatbázishiba");
    api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Adatbázishiba történt.",
        None,
    )
}

/// `GET /health` – az API és az adatbázis állapota.
async fn health(State(state): State<AppState>) -> Json<Health> {
    let database = sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&state.pool)
        .await
        .is_ok();

    Json(Health {
        status: if database { "ok" } else { "degraded" },
        service: "starless-api",
        version: env!("CARGO_PKG_VERSION"),
        database,
    })
}

/// `GET /api/v1/meta` – a célverzió adatai az adatbázisból.
async fn meta(State(state): State<AppState>) -> ApiResult<BuildInfo> {
    let builds = db::load_builds(&state.pool).await.map_err(db_error)?;
    builds
        .into_iter()
        .find(|build| build.is_target)
        .map(Json)
        .ok_or(api_error(
            StatusCode::NOT_FOUND,
            "A célverzió nem található az adatbázisban.",
            None,
        ))
}

/// `GET /api/v1/builds` – az ismert buildek az adatbázisból.
async fn builds(State(state): State<AppState>) -> ApiResult<Vec<BuildInfo>> {
    let builds = db::load_builds(&state.pool).await.map_err(db_error)?;
    Ok(Json(builds))
}

/// `GET /api/v1/news` – a kétnyelvű hírkatalógus az adatbázisból.
async fn news(State(state): State<AppState>) -> ApiResult<NewsCatalog> {
    let catalog = db::load_news(&state.pool).await.map_err(db_error)?;
    Ok(Json(catalog))
}

/// `GET /api/v1/news/{slug}` – egy hír a magyar vagy angol slug alapján.
async fn news_item(Path(slug): Path<String>, State(state): State<AppState>) -> ApiResult<NewsItem> {
    match db::find_news(&state.pool, &slug).await.map_err(db_error)? {
        Some(item) => Ok(Json(item)),
        None => Err(api_error(
            StatusCode::NOT_FOUND,
            "A keresett hír nem található.",
            Some(slug),
        )),
    }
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

    let db_path = std::env::var_os("STARLESS_DB_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("starless.db"));

    let pool = db::connect(&db_path).await.unwrap_or_else(|error| {
        panic!(
            "nem sikerült megnyitni az adatbázist ({}): {error}",
            db_path.display()
        )
    });
    db::init(&pool)
        .await
        .unwrap_or_else(|error| panic!("nem sikerült inicializálni az adatbázist: {error}"));
    tracing::info!(path = %db_path.display(), "SQLite adatbázis kész");

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/v1/meta", get(meta))
        .route("/api/v1/builds", get(builds))
        .route("/api/v1/news", get(news))
        .route("/api/v1/news/{slug}", get(news_item))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(AppState { pool });

    let bind = std::env::var("STARLESS_BIND").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let addr: SocketAddr = bind
        .parse()
        .unwrap_or_else(|error| panic!("érvénytelen STARLESS_BIND cím ({bind}): {error}"));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|error| panic!("nem sikerült a {addr} címre kötni: {error}"));
    tracing::info!("starless-api fut: http://{addr}");

    axum::serve(listener, app).await.expect("szerverhiba");
}
