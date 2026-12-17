use std::net::SocketAddr;
use std::path::PathBuf;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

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

    let pool = starless_api::db::connect(&db_path)
        .await
        .unwrap_or_else(|error| {
            panic!(
                "nem sikerült megnyitni az adatbázist ({}): {error}",
                db_path.display()
            )
        });
    starless_api::db::init(&pool)
        .await
        .unwrap_or_else(|error| panic!("nem sikerült inicializálni az adatbázist: {error}"));
    tracing::info!(path = %db_path.display(), "SQLite adatbázis kész");

    let reseed = std::env::var("STARLESS_RESEED").is_ok_and(|value| {
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("igen")
    });
    if reseed {
        starless_api::db::reseed(&pool)
            .await
            .unwrap_or_else(|error| {
                panic!("nem sikerült újratölteni a beépített tartalmat: {error}")
            });
        tracing::info!("beépített hírek és célverzió újratöltve (STARLESS_RESEED)");
    }

    let admin_token = std::env::var("STARLESS_ADMIN_TOKEN")
        .ok()
        .filter(|token| !token.trim().is_empty());
    if admin_token.is_some() {
        tracing::info!("admin végpontok bekapcsolva (POST/PUT/DELETE /api/v1/news)");
    } else {
        tracing::warn!(
            "STARLESS_ADMIN_TOKEN nincs beállítva – az írási végpontok 503-at adnak, az API csak olvasható"
        );
    }
    let app = starless_api::router(pool, admin_token);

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
