//! A Starless HTTP API könyvtár-része (router, kezelők, hibakezelés), hogy a
//! bináris mellett tesztekből is közvetlenül hívható legyen.

pub mod db;

use axum::{
    extract::{rejection::JsonRejection, Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use sqlx::sqlite::SqlitePool;
use starless_core::{BuildInfo, NewsCatalog, NewsItem};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

/// Az API megosztott állapota: adatbázis-pool és opcionális admin token.
#[derive(Clone)]
pub struct AppState {
    pool: SqlitePool,
    admin_token: Option<String>,
}

impl AppState {
    pub fn new(pool: SqlitePool, admin_token: Option<String>) -> Self {
        let admin_token = admin_token.filter(|token| !token.trim().is_empty());
        Self { pool, admin_token }
    }
}

/// Felépíti az API routerét (ugyanaz élesben és a tesztekben is).
pub fn router(pool: SqlitePool, admin_token: Option<String>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/meta", get(meta))
        .route("/api/v1/builds", get(builds))
        .route("/api/v1/news", get(news).post(create_news))
        .route(
            "/api/v1/news/{slug}",
            get(news_item).put(update_news).delete(delete_news),
        )
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(AppState::new(pool, admin_token))
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: &'static str,
    version: &'static str,
    database: bool,
    admin_enabled: bool,
}

#[derive(Serialize)]
struct ApiErrorBody {
    error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    slug: Option<String>,
}

/// Hibaválasz: JSON törzs a megfelelő HTTP státusszal.
struct ApiFailure {
    status: StatusCode,
    body: ApiErrorBody,
}

impl IntoResponse for ApiFailure {
    fn into_response(self) -> Response {
        (self.status, Json(self.body)).into_response()
    }
}

type ApiResult<T> = Result<T, ApiFailure>;

fn failure(status: StatusCode, message: impl Into<String>, slug: Option<String>) -> ApiFailure {
    ApiFailure {
        status,
        body: ApiErrorBody {
            error: message.into(),
            slug,
        },
    }
}

fn db_failure(error: sqlx::Error) -> ApiFailure {
    tracing::error!(%error, "adatbázishiba");
    failure(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Adatbázishiba történt.",
        None,
    )
}

fn write_failure(error: sqlx::Error) -> ApiFailure {
    if error
        .as_database_error()
        .is_some_and(|db| db.is_unique_violation())
    {
        failure(
            StatusCode::CONFLICT,
            "Már létezik hír ezzel az id-val vagy valamelyik sluggal.",
            None,
        )
    } else {
        db_failure(error)
    }
}

fn json_body<T>(payload: Result<Json<T>, JsonRejection>) -> ApiResult<T> {
    payload.map(|Json(value)| value).map_err(|rejection| {
        failure(
            StatusCode::BAD_REQUEST,
            format!("Érvénytelen kérés JSON: {}", rejection.body_text()),
            None,
        )
    })
}

/// Egyszerű, hosszfüggetlen idejű összehasonlítás az admin tokenhez.
fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right) {
        diff |= a ^ b;
    }
    diff == 0
}

/// Ellenőrzi az `Authorization: Bearer <token>` fejlécet az írási végpontokon.
fn require_admin(state: &AppState, headers: &HeaderMap) -> ApiResult<()> {
    let Some(expected) = state.admin_token.as_deref() else {
        return Err(failure(
            StatusCode::SERVICE_UNAVAILABLE,
            "Az admin végpontok ki vannak kapcsolva: állítsd be a STARLESS_ADMIN_TOKEN környezeti változót.",
            None,
        ));
    };

    let provided = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, token)| token.trim());

    match provided {
        Some(token) if constant_time_eq(token.as_bytes(), expected.as_bytes()) => Ok(()),
        _ => Err(failure(
            StatusCode::UNAUTHORIZED,
            "Hiányzó vagy hibás admin token.",
            None,
        )),
    }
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
        admin_enabled: state.admin_token.is_some(),
    })
}

/// `GET /api/v1/meta` – a célverzió adatai az adatbázisból.
async fn meta(State(state): State<AppState>) -> ApiResult<Json<BuildInfo>> {
    let builds = db::load_builds(&state.pool).await.map_err(db_failure)?;
    builds
        .into_iter()
        .find(|build| build.is_target)
        .map(Json)
        .ok_or_else(|| {
            failure(
                StatusCode::NOT_FOUND,
                "A célverzió nem található az adatbázisban.",
                None,
            )
        })
}

/// `GET /api/v1/builds` – az ismert buildek az adatbázisból.
async fn builds(State(state): State<AppState>) -> ApiResult<Json<Vec<BuildInfo>>> {
    let builds = db::load_builds(&state.pool).await.map_err(db_failure)?;
    Ok(Json(builds))
}

/// `GET /api/v1/news` – a kétnyelvű hírkatalógus az adatbázisból.
async fn news(State(state): State<AppState>) -> ApiResult<Json<NewsCatalog>> {
    let catalog = db::load_news(&state.pool).await.map_err(db_failure)?;
    Ok(Json(catalog))
}

/// `GET /api/v1/news/{slug}` – egy hír a magyar vagy angol slug alapján.
async fn news_item(
    Path(slug): Path<String>,
    State(state): State<AppState>,
) -> ApiResult<Json<NewsItem>> {
    match db::find_news(&state.pool, &slug)
        .await
        .map_err(db_failure)?
    {
        Some(item) => Ok(Json(item)),
        None => Err(failure(
            StatusCode::NOT_FOUND,
            "A keresett hír nem található.",
            Some(slug),
        )),
    }
}

/// `POST /api/v1/news` – új hír létrehozása (admin token kell).
async fn create_news(
    State(state): State<AppState>,
    headers: HeaderMap,
    payload: Result<Json<NewsItem>, JsonRejection>,
) -> ApiResult<(StatusCode, Json<NewsItem>)> {
    require_admin(&state, &headers)?;
    let mut item = json_body(payload)?;
    item.normalize();
    item.validate().map_err(|message| {
        failure(
            StatusCode::UNPROCESSABLE_ENTITY,
            message,
            Some(item.id.clone()),
        )
    })?;

    db::insert_news(&state.pool, &item)
        .await
        .map_err(write_failure)?;
    Ok((StatusCode::CREATED, Json(item)))
}

/// `PUT /api/v1/news/{id}` – meglévő hír módosítása (admin token kell).
async fn update_news(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    payload: Result<Json<NewsItem>, JsonRejection>,
) -> ApiResult<Json<NewsItem>> {
    require_admin(&state, &headers)?;
    let mut item = json_body(payload)?;
    item.normalize();
    if item.id != id {
        return Err(failure(
            StatusCode::BAD_REQUEST,
            "A törzsben lévő id egyezzen meg az útvonalban szereplő id-val.",
            Some(id),
        ));
    }
    item.validate().map_err(|message| {
        failure(
            StatusCode::UNPROCESSABLE_ENTITY,
            message,
            Some(item.id.clone()),
        )
    })?;

    match db::update_news(&state.pool, &id, &item)
        .await
        .map_err(write_failure)?
    {
        true => Ok(Json(item)),
        false => Err(failure(
            StatusCode::NOT_FOUND,
            "A szerkesztendő hír nem található.",
            Some(id),
        )),
    }
}

/// `DELETE /api/v1/news/{id}` – hír törlése (admin token kell).
async fn delete_news(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    require_admin(&state, &headers)?;
    match db::delete_news(&state.pool, &id)
        .await
        .map_err(db_failure)?
    {
        true => Ok(StatusCode::NO_CONTENT),
        false => Err(failure(
            StatusCode::NOT_FOUND,
            "A törlendő hír nem található.",
            Some(id),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Method, Request};
    use serde_json::{json, Value};
    use sqlx::sqlite::SqlitePoolOptions;
    use tower::ServiceExt;

    async fn test_app(admin_token: Option<&str>) -> Router {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memória SQLite");
        db::init(&pool).await.expect("inicializálás");
        router(pool, admin_token.map(str::to_string))
    }

    async fn request(
        app: &Router,
        method: Method,
        uri: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(token) = token {
            builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let body = match body {
            Some(value) => {
                builder = builder.header(header::CONTENT_TYPE, "application/json");
                Body::from(value.to_string())
            }
            None => Body::empty(),
        };
        let response = app
            .clone()
            .oneshot(builder.body(body).expect("kérés"))
            .await
            .expect("válasz");
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("törzs");
        let json = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("JSON törzs")
        };
        (status, json)
    }

    fn sample_news() -> Value {
        json!({
            "id": "uj-funkcio",
            "date": "2026-12-17",
            "tag": { "hu": "Fejlesztés", "en": "Development" },
            "slug": { "hu": "uj-funkcio-magyar", "en": "new-feature-english" },
            "title": { "hu": "Új funkció érkezett", "en": "A new feature has arrived" },
            "excerpt": { "hu": "Rövid magyar összefoglaló.", "en": "Short English summary." },
            "body": {
                "hu": ["Első magyar bekezdés.", "  ", "Második bekezdés."],
                "en": ["First English paragraph."]
            }
        })
    }

    #[tokio::test]
    async fn public_endpoints_serve_the_database_content() {
        let app = test_app(None).await;

        let (status, health) = request(&app, Method::GET, "/health", None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(health["status"], "ok");
        assert_eq!(health["database"], true);
        assert_eq!(health["admin_enabled"], false);

        let (status, meta) = request(&app, Method::GET, "/api/v1/meta", None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(meta["id"], "13.40");
        assert_eq!(meta["cl"], 14113327);

        let (status, builds) = request(&app, Method::GET, "/api/v1/builds", None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(builds.as_array().map(Vec::len), Some(1));

        let (status, catalog) = request(&app, Method::GET, "/api/v1/news", None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(catalog["items"].as_array().map(Vec::len), Some(5));

        let (status, item) = request(
            &app,
            Method::GET,
            "/api/v1/news/starless-launcher-v0-released",
            None,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(item["id"], "launcher-v0");

        let (status, missing) = request(&app, Method::GET, "/api/v1/news/nope", None, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(missing["slug"], "nope");
        assert!(missing["error"]
            .as_str()
            .is_some_and(|text| !text.is_empty()));
    }

    #[tokio::test]
    async fn write_endpoints_are_disabled_without_admin_token() {
        let app = test_app(None).await;

        let (status, body) = request(
            &app,
            Method::POST,
            "/api/v1/news",
            Some("barmi"),
            Some(sample_news()),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(body["error"]
            .as_str()
            .is_some_and(|text| text.contains("STARLESS_ADMIN_TOKEN")));

        let (status, _) =
            request(&app, Method::DELETE, "/api/v1/news/launcher-v0", None, None).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn admin_token_protects_the_crud_endpoints() {
        let app = test_app(Some("titkos-token")).await;

        let (status, health) = request(&app, Method::GET, "/health", None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(health["admin_enabled"], true);

        // Token nélkül / rossz tokennel tiltva.
        for token in [None, Some("rossz-token")] {
            let (status, _) = request(
                &app,
                Method::POST,
                "/api/v1/news",
                token,
                Some(sample_news()),
            )
            .await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "token: {token:?}");
        }

        // Létrehozás: az üres bekezdés kiszűrve, a szövegek levágva.
        let (status, created) = request(
            &app,
            Method::POST,
            "/api/v1/news",
            Some("titkos-token"),
            Some(sample_news()),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(
            created["body"]["hu"],
            json!(["Első magyar bekezdés.", "Második bekezdés."])
        );

        // Megjelenik a nyilvános listában és slug alapján is elérhető.
        let (status, catalog) = request(&app, Method::GET, "/api/v1/news", None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(catalog["items"].as_array().map(Vec::len), Some(6));
        let (status, found) = request(
            &app,
            Method::GET,
            "/api/v1/news/uj-funkcio-magyar",
            None,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(found["title"]["hu"], "Új funkció érkezett");

        // Duplikált slug → 409.
        let (status, conflict) = request(
            &app,
            Method::POST,
            "/api/v1/news",
            Some("titkos-token"),
            Some(sample_news()),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(conflict["error"]
            .as_str()
            .is_some_and(|text| text.contains("Már létezik")));

        // Módosítás: id egyezés kell, aztán mentés.
        let mut edited = sample_news();
        edited["id"] = json!("mas-id");
        let (status, _) = request(
            &app,
            Method::PUT,
            "/api/v1/news/uj-funkcio",
            Some("titkos-token"),
            Some(edited),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let mut edited = sample_news();
        edited["title"]["en"] = json!("Updated English title");
        let (status, updated) = request(
            &app,
            Method::PUT,
            "/api/v1/news/uj-funkcio",
            Some("titkos-token"),
            Some(edited),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(updated["title"]["en"], "Updated English title");

        let (status, _) = request(
            &app,
            Method::PUT,
            "/api/v1/news/nincs-ilyen",
            Some("titkos-token"),
            Some({
                let mut value = sample_news();
                value["id"] = json!("nincs-ilyen");
                value["slug"]["hu"] = json!("nincs-ilyen-magyar");
                value["slug"]["en"] = json!("nincs-ilyen-english");
                value
            }),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // Törlés token nélkül tiltva, tokennel 204, utána 404.
        let (status, _) =
            request(&app, Method::DELETE, "/api/v1/news/uj-funkcio", None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let (status, body) = request(
            &app,
            Method::DELETE,
            "/api/v1/news/uj-funkcio",
            Some("titkos-token"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert_eq!(body, Value::Null);
        let (status, _) = request(
            &app,
            Method::DELETE,
            "/api/v1/news/uj-funkcio",
            Some("titkos-token"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let (_, catalog) = request(&app, Method::GET, "/api/v1/news", None, None).await;
        assert_eq!(catalog["items"].as_array().map(Vec::len), Some(5));
    }

    #[tokio::test]
    async fn invalid_news_payloads_return_json_errors() {
        let app = test_app(Some("titkos-token")).await;

        let mut bad_date = sample_news();
        bad_date["date"] = json!("2026-02-30");
        let (status, body) = request(
            &app,
            Method::POST,
            "/api/v1/news",
            Some("titkos-token"),
            Some(bad_date),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body["error"]
            .as_str()
            .is_some_and(|text| text.contains("dátum")));

        let (status, body) = request(
            &app,
            Method::POST,
            "/api/v1/news",
            Some("titkos-token"),
            Some(json!({ "id": "hianyos" })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["error"]
            .as_str()
            .is_some_and(|text| text.contains("JSON")));
    }
}
