//! Shared types and domain logic for the Starless project.

use std::path::Path;

use serde::{Deserialize, Serialize};

mod inject;
mod launcher;
mod local;
mod news;
pub use inject::*;
pub use launcher::*;
pub use local::*;
pub use news::*;

/// Build identifier of the version Starless targets first.
pub const TARGET_BUILD: &str = "13.40";
/// Chapter of the target version.
pub const TARGET_CHAPTER: u8 = 2;
/// Season of the target version.
pub const TARGET_SEASON: u8 = 3;
/// Content lock of the target build.
pub const TARGET_CL: u32 = 14113327;
/// Unreal Engine version of the target build.
pub const TARGET_UNREAL: &str = "4.25";

/// Metadata about a Fortnite build known to Starless.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildInfo {
    /// Build id, e.g. `"13.40"`.
    pub id: String,
    /// Chapter number, e.g. `2`.
    pub chapter: u8,
    /// Season number, e.g. `3`.
    pub season: u8,
    /// Human readable season name.
    pub season_name: String,
    /// Content lock.
    pub cl: u32,
    /// Unreal Engine version.
    pub unreal: String,
    /// Supported platforms.
    pub platforms: Vec<String>,
    /// Whether this is the version Starless targets first.
    pub is_target: bool,
}

/// Returns metadata for the target build (Chapter 2 Season 3, 13.40).
pub fn target_build_info() -> BuildInfo {
    BuildInfo {
        id: TARGET_BUILD.to_string(),
        chapter: TARGET_CHAPTER,
        season: TARGET_SEASON,
        season_name: "Chapter 2 Season 3".to_string(),
        cl: TARGET_CL,
        unreal: TARGET_UNREAL.to_string(),
        platforms: vec!["Windows".to_string(), "macOS".to_string()],
        is_target: true,
    }
}

/// Returns `true` if `id` refers to the target build (13.40).
pub fn is_target_build(id: &str) -> bool {
    id.trim().eq_ignore_ascii_case(TARGET_BUILD)
}

/// Tries to guess a build id (like `13.40`) from a path or file name.
pub fn guess_build_id(path: &Path) -> Option<String> {
    // Check the file name first, then walk up the path components.
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        if let Some(found) = find_version_like(name) {
            return Some(found);
        }
    }
    for component in path.components().rev() {
        let text = component.as_os_str().to_string_lossy();
        if let Some(found) = find_version_like(&text) {
            return Some(found);
        }
    }
    None
}

/// Finds the first `X.Y` (1-2 digits each) version-like token inside `input`.
fn find_version_like(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }

        let major_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let major_len = i - major_start;
        if major_len > 2 || i >= bytes.len() || bytes[i] != b'.' {
            continue;
        }

        let dot = i;
        i += 1;
        let minor_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let minor_len = i - minor_start;
        if minor_len == 0 || minor_len > 2 {
            continue;
        }

        let boundary_before = major_start == 0 || !bytes[major_start - 1].is_ascii_alphanumeric();
        let boundary_after = i == bytes.len() || !bytes[i].is_ascii_alphanumeric();
        if boundary_before && boundary_after {
            return Some(format!(
                "{}.{}",
                &input[major_start..dot],
                &input[minor_start..i]
            ));
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_build_info_is_consistent() {
        let info = target_build_info();
        assert_eq!(info.id, "13.40");
        assert_eq!(info.chapter, 2);
        assert_eq!(info.season, 3);
        assert!(info.is_target);
    }

    #[test]
    fn detects_target_build_in_folder_name() {
        assert_eq!(
            guess_build_id(Path::new(r"C:\Games\Fortnite-13.40")),
            Some("13.40".to_string())
        );
        assert!(is_target_build("13.40"));
        assert!(!is_target_build("14.40"));
    }

    #[test]
    fn ignores_long_numbers_and_dates() {
        assert_eq!(guess_build_id(Path::new("2026-12-15")), None);
        assert_eq!(
            guess_build_id(Path::new("Build_7.20_CL")),
            Some("7.20".to_string())
        );
    }
}
