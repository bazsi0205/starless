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

    /// Trims surrounding whitespace and drops empty body paragraphs.
    pub fn normalize(&mut self) {
        self.id = self.id.trim().to_string();
        self.date = self.date.trim().to_string();
        for text in [
            &mut self.tag,
            &mut self.slug,
            &mut self.title,
            &mut self.excerpt,
        ] {
            text.hu = text.hu.trim().to_string();
            text.en = text.en.trim().to_string();
        }
        for body in [&mut self.body.hu, &mut self.body.en] {
            *body = body
                .iter()
                .map(|paragraph| paragraph.trim().to_string())
                .filter(|paragraph| !paragraph.is_empty())
                .collect();
        }
    }

    /// Checks the rules required for publishing a post (HU and EN content).
    pub fn validate(&self) -> Result<(), String> {
        if !is_valid_identifier(&self.id, 64) {
            return Err(
                "Az id 1–64 karakter lehet, csak kisbetűt, számot és kötőjelet tartalmazhat."
                    .to_string(),
            );
        }
        if !is_valid_iso_date(&self.date) {
            return Err("A dátum formátuma ÉÉÉÉ-HH-NN legyen (valós dátummal).".to_string());
        }
        if !is_valid_slug(&self.slug.hu) || !is_valid_slug(&self.slug.en) {
            return Err(
                "A slug csak kisbetűt, számot és kötőjelet tartalmazhat (max 140 karakter)."
                    .to_string(),
            );
        }
        if self.slug.hu == self.slug.en {
            return Err("A magyar és az angol slug nem lehet azonos.".to_string());
        }

        for (lang, tag, title, excerpt, body) in [
            (
                "magyar",
                &self.tag.hu,
                &self.title.hu,
                &self.excerpt.hu,
                &self.body.hu,
            ),
            (
                "angol",
                &self.tag.en,
                &self.title.en,
                &self.excerpt.en,
                &self.body.en,
            ),
        ] {
            if tag.is_empty() || tag.chars().count() > 40 {
                return Err(format!(
                    "A(z) {lang} címke kötelező, legfeljebb 40 karakter lehet."
                ));
            }
            if title.is_empty() || title.chars().count() > 140 {
                return Err(format!(
                    "A(z) {lang} cím kötelező, legfeljebb 140 karakter lehet."
                ));
            }
            if excerpt.is_empty() || excerpt.chars().count() > 320 {
                return Err(format!(
                    "A(z) {lang} összefoglaló kötelező, legfeljebb 320 karakter lehet."
                ));
            }
            if body.is_empty() || body.len() > 20 {
                return Err(format!("A(z) {lang} törzs 1–20 bekezdésből álljon."));
            }
            if body
                .iter()
                .any(|paragraph| paragraph.is_empty() || paragraph.chars().count() > 2000)
            {
                return Err(format!(
                    "A(z) {lang} bekezdések nem üresek és legfeljebb 2000 karakteresek lehetnek."
                ));
            }
        }

        Ok(())
    }
}

/// Lowercase ASCII identifier: letters, digits and single hyphens, no edge hyphen.
fn is_valid_identifier(value: &str, max_len: usize) -> bool {
    !value.is_empty()
        && value.len() <= max_len
        && !value.starts_with('-')
        && !value.ends_with('-')
        && !value.contains("--")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// A slug is a slightly longer identifier with the same character rules.
fn is_valid_slug(value: &str) -> bool {
    is_valid_identifier(value, 140)
}

fn is_valid_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let number = |range: std::ops::Range<usize>| -> Option<u32> {
        if bytes[range.clone()]
            .iter()
            .all(|byte| byte.is_ascii_digit())
        {
            value[range].parse().ok()
        } else {
            None
        }
    };
    let (Some(year), Some(month), Some(day)) = (number(0..4), number(5..7), number(8..10)) else {
        return false;
    };
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=max_day).contains(&day)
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

    #[test]
    fn every_embedded_item_passes_validation() {
        for item in &news_catalog().items {
            assert!(
                item.validate().is_ok(),
                "{}: {:?}",
                item.id,
                item.validate()
            );
        }
    }

    #[test]
    fn normalize_trims_and_drops_empty_paragraphs() {
        let mut item = news_catalog().items[0].clone();
        item.id = format!("  {}  ", item.id);
        item.title.hu = format!(" {} ", item.title.hu);
        item.body.en = vec!["  első  ".into(), "   ".into(), "második".into()];
        item.normalize();

        let reference = &news_catalog().items[0];
        assert_eq!(item.id, reference.id);
        assert_eq!(item.title.hu, reference.title.hu);
        assert_eq!(
            item.body.en,
            vec!["első".to_string(), "második".to_string()]
        );
    }

    #[test]
    fn validation_rejects_bad_content() {
        let valid = news_catalog().items[0].clone();
        assert!(valid.validate().is_ok());

        let mut wrong_id = valid.clone();
        wrong_id.id = "Nagy Betű".into();
        assert!(wrong_id.validate().is_err());

        let mut wrong_date = valid.clone();
        wrong_date.date = "2026-02-30".into();
        assert!(wrong_date.validate().is_err());
        wrong_date.date = "2024-02-29".into();
        assert!(wrong_date.validate().is_ok());

        let mut same_slugs = valid.clone();
        same_slugs.slug.en = same_slugs.slug.hu.clone();
        assert!(same_slugs.validate().is_err());

        let mut empty_body = valid.clone();
        empty_body.body.hu.clear();
        assert!(empty_body.validate().is_err());

        let mut empty_title = valid.clone();
        empty_title.title.en = "   ".into();
        empty_title.normalize();
        assert!(empty_title.validate().is_err());

        let mut missing_tag = valid.clone();
        missing_tag.tag.hu.clear();
        assert!(missing_tag.validate().is_err());
    }
}
