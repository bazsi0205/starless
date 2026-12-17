//! SQLite adatbázis-réteg az API-hoz.
//!
//! A séma a `migrations/` mappában él (SQLx migrációk). Első induláskor a
//! beépített hírkatalógusból (`web/content/news.json`) és a célverzió
//! adataiból feltöltjük a táblákat; utána az adatbázis a hírek elsődleges
//! forrása, az admin végpontokon át szerkeszthető.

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

/// Lefuttatja a migrációkat, majd feltölti az adatbázist, ha még üres.
///
/// A híreket csak akkor seedeljük a beépített JSON-ból, ha a `news` tábla
/// üres – így az admin felületen át tett módosítások újraindítás után is
/// megmaradnak. A beépített tartalom visszaállításához `reseed()` kell.
pub async fn init(pool: &SqlitePool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    sqlx::migrate!("./migrations").run(pool).await?;

    let news_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM news")
        .fetch_one(pool)
        .await?;
    if news_count == 0 {
        upsert_catalog_news(pool).await?;
    }

    upsert_target_build(pool).await?;
    Ok(())
}

/// A beépített hírek és a célverzió beírása/frissítése (`STARLESS_RESEED=1`).
///
/// A `web/content/news.json`-ban szereplő híreket az id-jük alapján
/// felülírja, a csak az adatbázisban létező hírekhez nem nyúl.
pub async fn reseed(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    upsert_catalog_news(pool).await?;
    upsert_target_build(pool).await?;
    Ok(())
}

async fn upsert_catalog_news(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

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
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query(
        "INSERT INTO meta (key, value) VALUES ('news_updated', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(&news_catalog().updated)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

async fn upsert_target_build(pool: &SqlitePool) -> Result<(), sqlx::Error> {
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

const NEWS_COLUMNS: &str = "id, date, tag_hu, tag_en, slug_hu, slug_en, \
                            title_hu, title_en, excerpt_hu, excerpt_en, body_hu, body_en";

/// A teljes hírkatalógus az adatbázisból, a legújabb elöl.
pub async fn load_news(pool: &SqlitePool) -> Result<NewsCatalog, sqlx::Error> {
    let updated =
        sqlx::query_scalar::<_, String>("SELECT value FROM meta WHERE key = 'news_updated'")
            .fetch_optional(pool)
            .await?
            .unwrap_or_default();

    let query = format!("SELECT {NEWS_COLUMNS} FROM news ORDER BY date DESC, rowid ASC");
    let rows = sqlx::query(&query).fetch_all(pool).await?;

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

    let query = format!(
        "SELECT {NEWS_COLUMNS} FROM news
         WHERE slug_hu = ?1 COLLATE NOCASE OR slug_en = ?1 COLLATE NOCASE
         LIMIT 1"
    );
    let row = sqlx::query(&query).bind(slug).fetch_optional(pool).await?;

    row.as_ref().map(news_from_row).transpose()
}

/// Új hír beszúrása. Egyedi kulcs ütközése esetén `sqlx::Error`-t ad vissza
/// (`is_unique_violation()` igaz rá).
pub async fn insert_news(pool: &SqlitePool, item: &NewsItem) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO news (
            id, date, tag_hu, tag_en, slug_hu, slug_en,
            title_hu, title_en, excerpt_hu, excerpt_en, body_hu, body_en
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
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

    touch_news_updated(pool).await?;
    Ok(())
}

/// Meglévő hír frissítése az `id` alapján. `false`, ha nincs ilyen hír.
pub async fn update_news(
    pool: &SqlitePool,
    id: &str,
    item: &NewsItem,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE news SET
            date = ?2,
            tag_hu = ?3, tag_en = ?4,
            slug_hu = ?5, slug_en = ?6,
            title_hu = ?7, title_en = ?8,
            excerpt_hu = ?9, excerpt_en = ?10,
            body_hu = ?11, body_en = ?12
         WHERE id = ?1",
    )
    .bind(id)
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

    if result.rows_affected() > 0 {
        touch_news_updated(pool).await?;
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Hír törlése az `id` alapján. `false`, ha nincs ilyen hír.
pub async fn delete_news(pool: &SqlitePool, id: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM news WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await?;

    if result.rows_affected() > 0 {
        touch_news_updated(pool).await?;
        Ok(true)
    } else {
        Ok(false)
    }
}

async fn touch_news_updated(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT OR IGNORE INTO meta (key, value) VALUES ('news_updated', date('now'))")
        .execute(pool)
        .await?;
    sqlx::query("UPDATE meta SET value = date('now') WHERE key = 'news_updated'")
        .execute(pool)
        .await?;
    Ok(())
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

    fn sample_item() -> NewsItem {
        NewsItem {
            id: "teszt-hir".into(),
            date: "2026-12-17".into(),
            tag: LocalizedText {
                hu: "Teszt".into(),
                en: "Test".into(),
            },
            slug: LocalizedText {
                hu: "teszt-hir-magyar".into(),
                en: "test-news-english".into(),
            },
            title: LocalizedText {
                hu: "Teszt hír".into(),
                en: "Test news".into(),
            },
            excerpt: LocalizedText {
                hu: "Rövid összefoglaló.".into(),
                en: "Short summary.".into(),
            },
            body: LocalizedParagraphs {
                hu: vec!["Első bekezdés.".into()],
                en: vec!["First paragraph.".into()],
            },
        }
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
    async fn crud_round_trip_keeps_news_updated_fresh() {
        let pool = memory_pool().await;
        init(&pool).await.expect("inicializálás");
        sqlx::query("UPDATE meta SET value = '2000-01-01' WHERE key = 'news_updated'")
            .execute(&pool)
            .await
            .expect("dátum visszaállítása");

        let mut item = sample_item();
        item.validate().expect("érvényes minta");
        insert_news(&pool, &item).await.expect("beszúrás");

        let found = find_news(&pool, "teszt-hir-magyar")
            .await
            .expect("keresés")
            .expect("megvan");
        assert_eq!(found, item);
        assert_eq!(load_news(&pool).await.expect("hírek").items.len(), 6);

        // Duplikált id vagy slug nem szúrható be.
        let duplicate = insert_news(&pool, &item).await.expect_err("ütközés");
        assert!(
            duplicate
                .as_database_error()
                .is_some_and(|error| error.is_unique_violation()),
            "{duplicate:?}"
        );

        item.title.en = "Updated test news".into();
        assert!(update_news(&pool, &item.id, &item)
            .await
            .expect("frissítés"));
        assert!(!update_news(&pool, "nincs-ilyen", &item)
            .await
            .expect("hiányzó"));

        let after_update = find_news(&pool, "test-news-english")
            .await
            .expect("keresés")
            .expect("megvan");
        assert_eq!(after_update.title.en, "Updated test news");

        let catalog = load_news(&pool).await.expect("hírek");
        assert_eq!(catalog.items[0].id, item.id, "a legújabb dátum elöl");
        let today: String = sqlx::query_scalar("SELECT date('now')")
            .fetch_one(&pool)
            .await
            .expect("mai dátum");
        assert_eq!(catalog.updated, today, "a frissítés dátuma a mai nap");

        assert!(delete_news(&pool, &item.id).await.expect("törlés"));
        assert!(!delete_news(&pool, &item.id).await.expect("törlés újra"));
        assert!(find_news(&pool, &item.slug.hu)
            .await
            .expect("keresés")
            .is_none());
        assert_eq!(load_news(&pool).await.expect("hírek").items.len(), 5);
    }

    #[tokio::test]
    async fn init_keeps_admin_edits_and_reseed_restores_the_built_in_catalog() {
        let pool = memory_pool().await;
        init(&pool).await.expect("első inicializálás");

        let original = news_catalog().items[0].clone();
        let mut edited = original.clone();
        edited.title.hu = "Kézzel szerkesztett cím".into();
        assert!(update_news(&pool, &original.id, &edited)
            .await
            .expect("szerkesztés"));
        insert_news(&pool, &sample_item()).await.expect("új hír");

        // Újraindítás: a szerkesztett hír és az új hír is megmarad.
        init(&pool).await.expect("második inicializálás");
        let stored = find_news(&pool, &original.slug.hu)
            .await
            .expect("keresés")
            .expect("megvan");
        assert_eq!(stored.title.hu, "Kézzel szerkesztett cím");
        assert_eq!(load_news(&pool).await.expect("hírek").items.len(), 6);

        // Reseed: a beépített hír visszaáll, a csak DB-ben lévő hír megmarad.
        reseed(&pool).await.expect("reseed");
        let restored = find_news(&pool, &original.slug.hu)
            .await
            .expect("keresés")
            .expect("megvan");
        assert_eq!(restored.title.hu, original.title.hu);
        let catalog = load_news(&pool).await.expect("hírek");
        assert_eq!(catalog.items.len(), 6);
        assert_eq!(catalog.updated, news_catalog().updated);
        assert_eq!(load_builds(&pool).await.expect("buildek").len(), 1);
    }
}
