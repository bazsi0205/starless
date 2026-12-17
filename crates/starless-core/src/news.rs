//! News content shared by the API and the website.
//!
//! The single source of truth is `web/content/news.json` (bilingual HU/EN).
//! It is embedded at compile time, so the API and tests do not need runtime
//! file access and the website can fall back to the same file.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// Text available in Hungarian (`hu`) and English (`en`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalizedText {
    pub hu: String,
    pub en: String,
}

impl LocalizedText {
    /// Returns the text for `lang`; unknown languages fall back to Hungarian.
    pub fn pick(&self, lang: &str) -> &str {
        if lang.eq_ignore_ascii_case("en") {
            &self.en
        } else {
            &self.hu
        }
    }
}

/// Paragraphs per language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalizedParagraphs {
    pub hu: Vec<String>,
    pub en: Vec<String>,
}

impl LocalizedParagraphs {
    /// Returns the paragraphs for `lang`; unknown languages fall back to Hungarian.
    pub fn pick(&self, lang: &str) -> &[String] {
        if lang.eq_ignore_ascii_case("en") {
            &self.en
        } else {
            &self.hu
        }
    }
}

/// A single news post.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsItem {
    pub id: String,
    /// Publication date in `YYYY-MM-DD` form.
    pub date: String,
    pub tag: LocalizedText,
    /// URL slug per language.
    pub slug: LocalizedText,
    pub title: LocalizedText,
    pub excerpt: LocalizedText,
    pub body: LocalizedParagraphs,
}

impl NewsItem {
    /// Returns the slug used for `lang`.
    pub fn slug_for(&self, lang: &str) -> &str {
        self.slug.pick(lang)
    }
}

/// The full news catalog, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsCatalog {
    /// Date of the latest change (`YYYY-MM-DD`).
    #[serde(default)]
    pub updated: String,
    pub items: Vec<NewsItem>,
}

impl NewsCatalog {
    /// Finds a post by its Hungarian or English slug.
    pub fn find_by_slug(&self, slug: &str) -> Option<&NewsItem> {
        let slug = slug.trim();
        if slug.is_empty() {
            return None;
        }
        self.items.iter().find(|item| {
            item.slug.hu.eq_ignore_ascii_case(slug) || item.slug.en.eq_ignore_ascii_case(slug)
        })
    }
}

const NEWS_JSON: &str = include_str!("../../../web/content/news.json");

/// Returns the embedded news catalog (parsed once).
pub fn news_catalog() -> &'static NewsCatalog {
    static CATALOG: OnceLock<NewsCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(NEWS_JSON).expect("a web/content/news.json nem érvényes JSON")
    })
}

/// Finds a post in the embedded catalog by Hungarian or English slug.
pub fn find_news_by_slug(slug: &str) -> Option<&'static NewsItem> {
    news_catalog().find_by_slug(slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_url_slug(value: &str) -> bool {
        !value.is_empty()
            && value
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    fn is_iso_date(value: &str) -> bool {
        let bytes = value.as_bytes();
        bytes.len() == 10
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes
                .iter()
                .enumerate()
                .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    }

    #[test]
    fn catalog_parses_and_has_items() {
        let catalog = news_catalog();
        assert!(catalog.items.len() >= 3, "legalább 3 hír kell");
        assert!(
            is_iso_date(&catalog.updated),
            "updated: {}",
            catalog.updated
        );
    }

    #[test]
    fn items_are_sorted_newest_first_with_unique_ids_and_slugs() {
        let catalog = news_catalog();
        for pair in catalog.items.windows(2) {
            assert!(
                pair[0].date >= pair[1].date,
                "a hírek legújabb elöl legyenek: {} < {}",
                pair[0].date,
                pair[1].date
            );
        }

        for (index, item) in catalog.items.iter().enumerate() {
            assert!(!item.id.trim().is_empty());
            for other in &catalog.items[index + 1..] {
                assert_ne!(item.id, other.id, "duplikált hír id: {}", item.id);
                assert_ne!(
                    item.slug.hu, other.slug.hu,
                    "duplikált magyar slug: {}",
                    item.slug.hu
                );
                assert_ne!(
                    item.slug.en, other.slug.en,
                    "duplikált angol slug: {}",
                    item.slug.en
                );
            }
        }
    }

    #[test]
    fn items_have_bilingual_content_and_valid_slugs() {
        for item in &news_catalog().items {
            assert!(
                is_iso_date(&item.date),
                "dátum: {} ({})",
                item.date,
                item.id
            );
            assert!(is_url_slug(&item.slug.hu), "magyar slug: {}", item.slug.hu);
            assert!(is_url_slug(&item.slug.en), "angol slug: {}", item.slug.en);
            assert_ne!(item.slug.hu, item.slug.en, "nyelvenkénti slug: {}", item.id);

            for lang in ["hu", "en"] {
                assert!(!item.title.pick(lang).trim().is_empty());
                assert!(!item.tag.pick(lang).trim().is_empty());
                assert!(!item.excerpt.pick(lang).trim().is_empty());
                let body = item.body.pick(lang);
                assert!(!body.is_empty(), "{} ({lang}) üres törzs", item.id);
                assert!(body.iter().all(|paragraph| !paragraph.trim().is_empty()));
            }
        }
    }

    #[test]
    fn finds_items_by_both_language_slugs() {
        let first = &news_catalog().items[0];
        assert_eq!(
            find_news_by_slug(&first.slug.hu).map(|item| item.id.as_str()),
            Some(first.id.as_str())
        );
        assert_eq!(
            find_news_by_slug(&first.slug.en).map(|item| item.id.as_str()),
            Some(first.id.as_str())
        );
        assert!(find_news_by_slug("nincs-ilyen-hir").is_none());
        assert!(find_news_by_slug("  ").is_none());
    }
}
