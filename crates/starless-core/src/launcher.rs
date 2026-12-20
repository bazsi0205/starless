//! Launcher-domain logic: finding a Fortnite installation, managing profiles,
//! persisting settings and starting the game executable.
//!
//! Everything in this module is independent of Tauri so it can be unit tested
//! and reused by the CLI as well.

use std::collections::VecDeque;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::{guess_build_id, is_target_build, LocalSettings};

/// File name of the Windows game client Starless launches.
pub const GAME_EXECUTABLE_NAME: &str = "FortniteClient-Win64-Shipping.exe";

/// Relative locations (inside a build root) that are checked first.
const KNOWN_EXECUTABLE_PATHS: &[&str] = &[
    "FortniteGame/Binaries/Win64/FortniteClient-Win64-Shipping.exe",
    "FortniteClient-Win64-Shipping.exe",
    "Binaries/Win64/FortniteClient-Win64-Shipping.exe",
    "Win64/FortniteClient-Win64-Shipping.exe",
];

/// Maximum directory depth used by the fallback search.
const MAX_SEARCH_DEPTH: usize = 6;
/// Safety cap so pointing Starless at `C:\` does not scan the whole disk.
const MAX_VISITED_DIRS: usize = 5_000;

/// Result of inspecting a folder (or executable) for a Fortnite build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedBuild {
    /// Build root folder (or the folder containing the selected executable).
    pub path: PathBuf,
    /// `FortniteClient-Win64-Shipping.exe` if one was found.
    pub executable: Option<PathBuf>,
    /// Version guessed from the folder name, e.g. `"13.40"`.
    pub build_id: Option<String>,
    /// Whether `build_id` matches the Starless target build.
    pub is_target: bool,
}

/// Errors produced while scanning a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    /// The given path does not exist.
    NotFound(PathBuf),
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScanError::NotFound(path) => {
                write!(f, "A megadott útvonal nem található: {}", path.display())
            }
        }
    }
}

impl std::error::Error for ScanError {}

/// Returns `true` if `path`'s file name is the Windows game client.
fn is_game_executable(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.eq_ignore_ascii_case(GAME_EXECUTABLE_NAME))
        .unwrap_or(false)
}

/// Tries to locate `FortniteClient-Win64-Shipping.exe` inside `path`.
///
/// `path` may be the build root, a sub-folder such as `Binaries/Win64`, or the
/// executable itself.
pub fn find_game_executable(path: &Path) -> Option<PathBuf> {
    if path.is_file() {
        return is_game_executable(path).then(|| path.to_path_buf());
    }
    if !path.is_dir() {
        return None;
    }

    for relative in KNOWN_EXECUTABLE_PATHS {
        let candidate = path.join(relative);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    find_executable_in_tree(path, MAX_SEARCH_DEPTH)
}

/// Breadth-first search with sorted children for deterministic results.
fn find_executable_in_tree(root: &Path, max_depth: usize) -> Option<PathBuf> {
    let mut queue = VecDeque::from([(root.to_path_buf(), 0usize)]);
    let mut visited = 0usize;

    while let Some((dir, depth)) = queue.pop_front() {
        visited += 1;
        if visited > MAX_VISITED_DIRS {
            break;
        }

        let Ok(read_dir) = fs::read_dir(&dir) else {
            continue;
        };
        let mut children: Vec<PathBuf> = read_dir
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .collect();
        children.sort();

        for child in &children {
            if child.is_file() && is_game_executable(child) {
                return Some(child.clone());
            }
        }

        if depth >= max_depth {
            continue;
        }

        for child in &children {
            // Do not follow symlinks / junctions to avoid loops.
            let is_real_dir = fs::symlink_metadata(child)
                .map(|meta| meta.file_type().is_dir() && !meta.file_type().is_symlink())
                .unwrap_or(false);
            if is_real_dir {
                queue.push_back((child.clone(), depth + 1));
            }
        }
    }

    None
}

/// Inspects a folder (or executable) and reports build id and executable.
pub fn scan_build_dir(path: &Path) -> Result<ScannedBuild, ScanError> {
    if !path.exists() {
        return Err(ScanError::NotFound(path.to_path_buf()));
    }

    let (root, executable) = if path.is_file() {
        let root = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| path.to_path_buf());
        let executable = is_game_executable(path).then(|| path.to_path_buf());
        (root, executable)
    } else {
        (path.to_path_buf(), find_game_executable(path))
    };

    let build_id = guess_build_id(&root);
    let is_target = build_id.as_deref().map(is_target_build).unwrap_or(false);

    Ok(ScannedBuild {
        path: root,
        executable,
        build_id,
        is_target,
    })
}

/// A saved game profile pointing at a local Fortnite installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    /// Stable unique identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Build root folder.
    pub path: PathBuf,
    /// Last known location of the game executable.
    #[serde(default)]
    pub executable: Option<PathBuf>,
    /// Extra command line arguments, separated by spaces (quotes supported).
    #[serde(default)]
    pub extra_args: String,
    /// Version guessed from the path, e.g. `"13.40"`.
    #[serde(default)]
    pub build_id: Option<String>,
    /// Whether this profile points at the Starless target build.
    #[serde(default)]
    pub is_target: bool,
}

impl Profile {
    /// Re-inspects the profile folder and updates the cached fields.
    pub fn refresh(&mut self) -> Result<ScannedBuild, ScanError> {
        let scan = scan_build_dir(&self.path)?;
        self.path = scan.path.clone();
        self.executable = scan.executable.clone();
        self.build_id = scan.build_id.clone();
        self.is_target = scan.is_target;
        Ok(scan)
    }

    /// Returns the executable to launch, re-checking the disk if needed.
    pub fn resolved_executable(&self) -> Option<PathBuf> {
        if let Some(executable) = &self.executable {
            if executable.is_file() {
                return Some(executable.clone());
            }
        }
        find_game_executable(&self.path)
    }
}

/// Persistent launcher settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// All saved profiles.
    #[serde(default)]
    pub profiles: Vec<Profile>,
    /// Id of the currently selected profile.
    #[serde(default)]
    pub selected_profile_id: Option<String>,
    /// "Starless Local" (B1 kit) options; older settings files default this.
    #[serde(default)]
    pub local: LocalSettings,
}

impl AppSettings {
    /// Returns the currently selected profile, falling back to the first one.
    pub fn selected(&self) -> Option<&Profile> {
        if let Some(id) = &self.selected_profile_id {
            if let Some(profile) = self.profiles.iter().find(|p| &p.id == id) {
                return Some(profile);
            }
        }
        self.profiles.first()
    }
}

/// Returns the default settings file path for a config directory.
pub fn settings_file_path(config_dir: &Path) -> PathBuf {
    config_dir.join("settings.json")
}

/// Loads settings from `path`; missing or unreadable files yield defaults.
pub fn load_settings(path: &Path) -> AppSettings {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Saves settings as pretty-printed JSON, creating parent folders if needed.
pub fn save_settings(path: &Path, settings: &AppSettings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut json = serde_json::to_string_pretty(settings)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    json.push('\n');
    fs::write(path, json)
}

fn canonical_or_owned(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn unique_profile_id(settings: &AppSettings) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let base = format!("p{millis}");

    let exists = |id: &str| settings.profiles.iter().any(|profile| profile.id == id);
    if !exists(&base) {
        return base;
    }
    let mut counter = 2u32;
    loop {
        let candidate = format!("{base}-{counter}");
        if !exists(&candidate) {
            return candidate;
        }
        counter += 1;
    }
}

/// Scans `path`, creates a profile and selects it in `settings`.
pub fn add_profile(settings: &mut AppSettings, name: &str, path: &Path) -> Result<Profile, String> {
    let scan = scan_build_dir(path).map_err(|error| error.to_string())?;

    let executable = scan.executable.clone().ok_or_else(|| {
        format!(
            "Ebben a mappában nem található {GAME_EXECUTABLE_NAME}. Válaszd ki a Fortnite telepítési mappáját, vagy közvetlenül a játék exe-jét."
        )
    })?;

    let scanned_root = canonical_or_owned(&scan.path);
    if settings
        .profiles
        .iter()
        .any(|profile| canonical_or_owned(&profile.path) == scanned_root)
    {
        return Err("Ez a mappa már szerepel a profilok között.".to_string());
    }

    let trimmed_name = name.trim();
    let display_name = if trimmed_name.is_empty() {
        match &scan.build_id {
            Some(build_id) => format!("Fortnite {build_id}"),
            None => scan
                .path
                .file_name()
                .and_then(|value| value.to_str())
                .filter(|value| !value.trim().is_empty())
                .unwrap_or("Fortnite")
                .to_string(),
        }
    } else {
        trimmed_name.to_string()
    };

    let profile = Profile {
        id: unique_profile_id(settings),
        name: display_name,
        path: scan.path,
        executable: Some(executable),
        extra_args: String::new(),
        build_id: scan.build_id,
        is_target: scan.is_target,
    };

    settings.profiles.push(profile.clone());
    settings.selected_profile_id = Some(profile.id.clone());
    Ok(profile)
}

/// Removes a profile by id and picks a new selection if needed.
pub fn remove_profile(settings: &mut AppSettings, id: &str) -> Result<Profile, String> {
    let index = settings
        .profiles
        .iter()
        .position(|profile| profile.id == id)
        .ok_or_else(|| "A profil nem található.".to_string())?;

    let removed = settings.profiles.remove(index);
    if settings.selected_profile_id.as_deref() == Some(id) {
        settings.selected_profile_id = settings.profiles.first().map(|profile| profile.id.clone());
    }
    Ok(removed)
}

/// Marks `id` as the selected profile.
pub fn select_profile(settings: &mut AppSettings, id: &str) -> Result<(), String> {
    if !settings.profiles.iter().any(|profile| profile.id == id) {
        return Err("A profil nem található.".to_string());
    }
    settings.selected_profile_id = Some(id.to_string());
    Ok(())
}

/// Splits a command line string into arguments; double quotes group words.
///
/// `-epicapp="Fortnite" -epicportal` becomes `["-epicapp=Fortnite", "-epicportal"]`.
pub fn split_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut has_token = false;

    for character in input.chars() {
        match character {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            value if value.is_whitespace() && !in_quotes => {
                if has_token {
                    args.push(std::mem::take(&mut current));
                    has_token = false;
                }
            }
            value => {
                current.push(value);
                has_token = true;
            }
        }
    }

    if has_token {
        args.push(current);
    }

    args
}

/// Spawns `executable` with `args`, using the executable's folder as the
/// working directory (Unreal games expect that).
pub fn launch_executable(executable: &Path, args: &[String]) -> io::Result<Child> {
    let mut command = Command::new(executable);
    if let Some(directory) = executable.parent() {
        command.current_dir(directory);
    }
    command.args(args);
    command.spawn()
}

/// Starts the game executable of `profile`.
///
/// Returns the spawned child together with the resolved executable and the
/// parsed arguments.
pub fn launch_profile(profile: &Profile) -> Result<(Child, PathBuf, Vec<String>), String> {
    let executable = profile.resolved_executable().ok_or_else(|| {
        format!(
            "Nem található a játék futtatható fájlja ({GAME_EXECUTABLE_NAME}). Ellenőrizd a mappa tartalmát, vagy frissítsd a profilt."
        )
    })?;
    let args = split_args(&profile.extra_args);
    let child = launch_executable(&executable, &args)
        .map_err(|error| format!("Nem sikerült elindítani a játékot: {error}"))?;
    Ok((child, executable, args))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeBuild {
        _dir: tempfile::TempDir,
        exe: PathBuf,
    }

    /// Creates `<temp>/Fortnite-13.40/FortniteGame/Binaries/Win64/FortniteClient-Win64-Shipping.exe`.
    fn fake_build() -> FakeBuild {
        let dir = tempfile::tempdir().expect("temp dir");
        let root = dir.path().join("Fortnite-13.40");
        let exe_dir = root.join("FortniteGame").join("Binaries").join("Win64");
        fs::create_dir_all(&exe_dir).expect("create dirs");
        let exe = exe_dir.join(GAME_EXECUTABLE_NAME);
        fs::write(&exe, b"fake").expect("write exe");
        FakeBuild { _dir: dir, exe }
    }

    #[test]
    fn finds_executable_via_known_path_and_tree_search() {
        let build = fake_build();
        let root = build
            .exe
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap();

        assert_eq!(find_game_executable(root), Some(build.exe.clone()));
        assert_eq!(find_game_executable(&build.exe), Some(build.exe.clone()));

        // A folder picked directly at `Win64` still resolves the executable.
        let win64 = build.exe.parent().unwrap();
        assert_eq!(find_game_executable(win64), Some(build.exe.clone()));
    }

    #[test]
    fn scan_detects_target_build_and_executable() {
        let build = fake_build();
        let root = build
            .exe
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap();

        let scan = scan_build_dir(root).expect("scan works");
        assert_eq!(scan.build_id.as_deref(), Some("13.40"));
        assert!(scan.is_target);
        assert_eq!(scan.executable, Some(build.exe.clone()));

        // Selecting the exe directly uses its folder as root and still detects 13.40.
        let scan_exe = scan_build_dir(&build.exe).expect("scan exe works");
        assert_eq!(scan_exe.path, build.exe.parent().unwrap());
        assert_eq!(scan_exe.build_id.as_deref(), Some("13.40"));
        assert_eq!(scan_exe.executable, Some(build.exe));
    }

    #[test]
    fn scan_reports_missing_paths_and_unknown_builds() {
        let missing = Path::new(r"C:\definitely\missing\starless-path");
        assert_eq!(
            scan_build_dir(missing),
            Err(ScanError::NotFound(missing.to_path_buf()))
        );

        let dir = tempfile::tempdir().expect("temp dir");
        let scan = scan_build_dir(dir.path()).expect("scan works");
        assert_eq!(scan.build_id, None);
        assert!(!scan.is_target);
        assert_eq!(scan.executable, None);
    }

    #[test]
    fn add_profile_validates_and_selects() {
        let build = fake_build();
        let root = build
            .exe
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let mut settings = AppSettings::default();

        let profile = add_profile(&mut settings, "", root).expect("profile added");
        assert_eq!(profile.name, "Fortnite 13.40");
        assert!(profile.is_target);
        assert_eq!(
            settings.selected_profile_id.as_deref(),
            Some(profile.id.as_str())
        );

        let duplicate = add_profile(&mut settings, "Második", root).unwrap_err();
        assert!(duplicate.contains("már szerepel"));

        let empty = tempfile::tempdir().expect("temp dir");
        let error = add_profile(&mut settings, "Üres", empty.path()).unwrap_err();
        assert!(error.contains(GAME_EXECUTABLE_NAME));
    }

    #[test]
    fn remove_and_select_profiles() {
        let build = fake_build();
        let root = build
            .exe
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let mut settings = AppSettings::default();
        let first = add_profile(&mut settings, "Első", root).expect("first profile");
        assert!(select_profile(&mut settings, &first.id).is_ok());
        assert!(select_profile(&mut settings, "nope").is_err());

        let removed = remove_profile(&mut settings, &first.id).expect("removed");
        assert_eq!(removed.id, first.id);
        assert!(settings.profiles.is_empty());
        assert_eq!(settings.selected_profile_id, None);
        assert!(remove_profile(&mut settings, &first.id).is_err());
    }

    #[test]
    fn settings_roundtrip_and_corrupt_file_fallback() {
        let build = fake_build();
        let root = build
            .exe
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let dir = tempfile::tempdir().expect("temp dir");
        let path = settings_file_path(dir.path());

        assert_eq!(load_settings(&path), AppSettings::default());

        let mut settings = AppSettings::default();
        add_profile(&mut settings, "Fő profil", root).expect("profile added");
        save_settings(&path, &settings).expect("saved");
        assert_eq!(load_settings(&path), settings);

        let raw = fs::read_to_string(&path).expect("read settings");
        assert!(raw.contains("\"extraArgs\""));
        assert!(raw.contains("\"selectedProfileId\""));

        fs::write(&path, "not json").expect("write corrupt");
        assert_eq!(load_settings(&path), AppSettings::default());
    }

    #[test]
    fn legacy_settings_without_local_section_use_defaults() {
        let raw = r#"{"profiles":[],"selectedProfileId":null}"#;
        let parsed: AppSettings = serde_json::from_str(raw).expect("parse legacy settings");
        assert_eq!(parsed.local, LocalSettings::default());

        let mut settings = AppSettings::default();
        settings.local.enabled = true;
        settings.local.with_client = true;
        settings.local.kit_path = Some(PathBuf::from(r"C:\starless-b1"));
        let json = serde_json::to_string(&settings).expect("serialize settings");
        assert!(json.contains("\"local\""), "{json}");
        let roundtrip: AppSettings = serde_json::from_str(&json).expect("parse settings");
        assert_eq!(roundtrip, settings);
    }

    #[test]
    fn split_args_handles_quotes_and_whitespace() {
        assert_eq!(split_args(""), Vec::<String>::new());
        assert_eq!(split_args("   "), Vec::<String>::new());
        assert_eq!(
            split_args("-epicapp=Fortnite  -epicportal"),
            vec!["-epicapp=Fortnite".to_string(), "-epicportal".to_string()]
        );
        assert_eq!(
            split_args(r#"-epicapp="Fortnite" -name "Starless Launcher""#),
            vec![
                "-epicapp=Fortnite".to_string(),
                "-name".to_string(),
                "Starless Launcher".to_string()
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn launches_executable_in_its_own_directory() {
        // cmd.exe exits successfully; verifies that spawning with an explicit
        // working directory and args works.
        let cmd = Path::new(r"C:\Windows\System32\cmd.exe");
        let mut child = launch_executable(cmd, &["/C".into(), "exit 0".into()]).expect("spawn cmd");
        let status = child.wait().expect("wait cmd");
        assert!(status.success());
    }
}
