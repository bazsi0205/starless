//! SQLite adatbázis-réteg az API-hoz.
//!
//! A séma a `migrations/` mappában él (SQLx migrációk). Induláskor a beépített
//! hírkatalógusból és a célverzió adataiból feltöltjük a táblákat, így az API
//! már adatbázisból szolgál ki – a későbbi admin/CRUD lépések alapja ez.

use std::path::Path;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions, SqliteRow};
use sqlx::Row;
use starless_core::{
    news_catalog, target_build_info, BuildInfo, LocalizedParagraphs, LocalizedText, NewsCatalog,
    NewsItem,
};

/// Kapcsolódik az SQLite adatbázishoz (ha nincs, létrehozza).
pub async fn connect(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .foreign_keys(true);

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
}

/// Lefuttatja a migrációkat, majd szinkronizálja a beépített tartalmat.
pub async fn init(pool: &SqlitePool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    sqlx::migrate!("./migrations").run(pool).await?;
    seed(pool).await?;
    Ok(())
}

/// A beépített hírek és a célverzió beírása/frissítése az adatbázisba.
///
/// A híreknél `UPSERT`-et használunk, így a `web/content/news.json`
/// módosításai újraindítás után is bekerülnek. A kézzel felvett, a JSON-ban
/// nem szereplő sorokat nem töröljük.
async fn seed(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    for item in &news_catalog().items {
        sqlx::query(
            "INSERT INTO news (
                id, date, tag_hu, tag_en, slug_hu, slug_en,
                title_hu, title_en, excerpt_hu, excerpt_en, body_hu, body_en
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            ON CONFLICT(id) DO UPDATE SET
                date = excluded.date,
                tag_hu = excluded.tag_hu,
                tag_en = excluded.tag_en,
                slug_hu = excluded.slug_hu,
                slug_en = excluded.slug_en,
                title_hu = excluded.title_hu,
                title_en = excluded.title_en,
                excerpt_hu = excluded.excerpt_hu,
                excerpt_en = excluded.excerpt_en,
                body_hu = excluded.body_hu,
                body_en = excluded.body_en",
        )
        .bind(&item.id)
        .bind(&item.date)
        .bind(&item.tag.hu)
        .bind(&item.tag.en)
        .bind(&item.slug.hu)
        .bind(&item.slug.en)
        .bind(&item.title.hu)
        .bind(&item.title.en)
        .bind(&item.excerpt.hu)
        .bind(&item.excerpt.en)
        .bind(body_to_json(&item.body.hu))
        .bind(body_to_json(&item.body.en))
        .execute(pool)
        .await?;
    }

    sqlx::query(
        "INSERT INTO meta (key, value) VALUES ('news_updated', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(&news_catalog().updated)
    .execute(pool)
    .await?;

    let build = target_build_info();
    sqlx::query(
        "INSERT INTO builds (id, chapter, season, season_name, cl, unreal, platforms, is_target)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(id) DO UPDATE SET
            chapter = excluded.chapter,
            season = excluded.season,
            season_name = excluded.season_name,
            cl = excluded.cl,
            unreal = excluded.unreal,
            platforms = excluded.platforms,
            is_target = excluded.is_target",
    )
    .bind(&build.id)
    .bind(i64::from(build.chapter))
    .bind(i64::from(build.season))
    .bind(&build.season_name)
    .bind(i64::from(build.cl))
    .bind(&build.unreal)
    .bind(platforms_to_json(&build.platforms))
    .bind(i64::from(build.is_target))
    .execute(pool)
    .await?;

    Ok(())
}

fn body_to_json(paragraphs: &[String]) -> String {
    serde_json::to_string(paragraphs).expect("a hír bekezdései sorosíthatók")
}

fn platforms_to_json(platforms: &[String]) -> String {
    serde_json::to_string(platforms).expect("a platformok sorosíthatók")
}

fn body_from_json(value: &str) -> Result<Vec<String>, sqlx::Error> {
    serde_json::from_str(value).map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

fn platforms_from_json(value: &str) -> Result<Vec<String>, sqlx::Error> {
    serde_json::from_str(value).map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

/// A teljes hírkatalógus az adatbázisból, a legújabb elöl.
pub async fn load_news(pool: &SqlitePool) -> Result<NewsCatalog, sqlx::Error> {
    let updated =
        sqlx::query_scalar::<_, String>("SELECT value FROM meta WHERE key = 'news_updated'")
            .fetch_optional(pool)
            .await?
            .unwrap_or_default();

    let rows = sqlx::query(
        "SELECT id, date, tag_hu, tag_en, slug_hu, slug_en,
                title_hu, title_en, excerpt_hu, excerpt_en, body_hu, body_en
         FROM news
         ORDER BY date DESC, rowid ASC",
    )
    .fetch_all(pool)
    .await?;

    let items = rows
        .iter()
        .map(news_from_row)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(NewsCatalog { updated, items })
}

/// Egy hír keresése magyar vagy angol slug alapján (kis/nagybetűtől függetlenül).
pub async fn find_news(pool: &SqlitePool, slug: &str) -> Result<Option<NewsItem>, sqlx::Error> {
    let slug = slug.trim();
    if slug.is_empty() {
        return Ok(None);
    }

    let row = sqlx::query(
        "SELECT id, date, tag_hu, tag_en, slug_hu, slug_en,
                title_hu, title_en, excerpt_hu, excerpt_en, body_hu, body_en
         FROM news
         WHERE slug_hu = ?1 COLLATE NOCASE OR slug_en = ?1 COLLATE NOCASE
         LIMIT 1",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?;

    row.as_ref().map(news_from_row).transpose()
}

/// Az összes ismert build, a célverzióval az élen.
pub async fn load_builds(pool: &SqlitePool) -> Result<Vec<BuildInfo>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, chapter, season, season_name, cl, unreal, platforms, is_target
         FROM builds
         ORDER BY is_target DESC, id DESC",
    )
    .fetch_all(pool)
    .await?;

    rows.iter().map(build_from_row).collect()
}

fn news_from_row(row: &SqliteRow) -> Result<NewsItem, sqlx::Error> {
    let body_hu: String = row.try_get("body_hu")?;
    let body_en: String = row.try_get("body_en")?;

    Ok(NewsItem {
        id: row.try_get("id")?,
        date: row.try_get("date")?,
        tag: LocalizedText {
            hu: row.try_get("tag_hu")?,
            en: row.try_get("tag_en")?,
        },
        slug: LocalizedText {
            hu: row.try_get("slug_hu")?,
            en: row.try_get("slug_en")?,
        },
        title: LocalizedText {
            hu: row.try_get("title_hu")?,
            en: row.try_get("title_en")?,
        },
        excerpt: LocalizedText {
            hu: row.try_get("excerpt_hu")?,
            en: row.try_get("excerpt_en")?,
        },
        body: LocalizedParagraphs {
            hu: body_from_json(&body_hu)?,
            en: body_from_json(&body_en)?,
        },
    })
}

fn build_from_row(row: &SqliteRow) -> Result<BuildInfo, sqlx::Error> {
    let platforms: String = row.try_get("platforms")?;
    let chapter: i64 = row.try_get("chapter")?;
    let season: i64 = row.try_get("season")?;
    let cl: i64 = row.try_get("cl")?;
    let is_target: i64 = row.try_get("is_target")?;

    Ok(BuildInfo {
        id: row.try_get("id")?,
        chapter: u8::try_from(chapter).map_err(decode_error)?,
        season: u8::try_from(season).map_err(decode_error)?,
        season_name: row.try_get("season_name")?,
        cl: u32::try_from(cl).map_err(decode_error)?,
        unreal: row.try_get("unreal")?,
        platforms: platforms_from_json(&platforms)?,
        is_target: is_target != 0,
    })
}

fn decode_error(error: std::num::TryFromIntError) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(error))
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn memory_pool() -> SqlitePool {
        SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memória SQLite")
    }

    #[tokio::test]
    async fn seeds_and_reads_the_news_catalog() {
        let pool = memory_pool().await;
        init(&pool).await.expect("inicializálás");

        let catalog = load_news(&pool).await.expect("hírek");
        assert_eq!(catalog.items.len(), news_catalog().items.len());
        assert_eq!(catalog.updated, news_catalog().updated);

        // A legújabb hír elöl van.
        assert!(catalog.items[0].date >= catalog.items[catalog.items.len() - 1].date);
        assert_eq!(catalog.items[0].title.hu, news_catalog().items[0].title.hu);
    }

    #[tokio::test]
    async fn finds_news_by_both_slugs_and_ignores_unknown() {
        let pool = memory_pool().await;
        init(&pool).await.expect("inicializálás");

        let first = &news_catalog().items[0];
        let by_hu = find_news(&pool, &first.slug.hu).await.expect("magyar slug");
        let by_en = find_news(&pool, &first.slug.en).await.expect("angol slug");
        assert_eq!(by_hu.map(|item| item.id), Some(first.id.clone()));
        assert_eq!(by_en.map(|item| item.id), Some(first.id.clone()));
        assert!(find_news(&pool, "nincs-ilyen-hir")
            .await
            .expect("üres")
            .is_none());
        assert!(find_news(&pool, "  ").await.expect("üres slug").is_none());
    }

    #[tokio::test]
    async fn seeds_the_target_build() {
        let pool = memory_pool().await;
        init(&pool).await.expect("inicializálás");

        let builds = load_builds(&pool).await.expect("buildek");
        assert_eq!(builds.len(), 1);
        assert_eq!(builds[0], target_build_info());
    }

    #[tokio::test]
    async fn reseeding_updates_changed_rows_without_duplicates() {
        let pool = memory_pool().await;
        init(&pool).await.expect("első inicializálás");
        init(&pool).await.expect("második inicializálás");

        let catalog = load_news(&pool).await.expect("hírek");
        assert_eq!(catalog.items.len(), news_catalog().items.len());
        assert_eq!(load_builds(&pool).await.expect("buildek").len(), 1);
    }
}
