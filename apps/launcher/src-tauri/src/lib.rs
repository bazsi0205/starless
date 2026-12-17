//! Starless Launcher – Tauri backend.
//!
//! The heavy lifting (scanning, profiles, settings, launching) lives in
//! `starless-core`; this layer exposes it to the React UI as Tauri commands
//! and keeps track of running game processes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::{Mutex, MutexGuard};

use serde::Serialize;
use starless_core::{
    add_profile as add_profile_to_settings, launch_profile as launch_profile_process,
    load_settings, news_catalog, remove_profile as remove_profile_from_settings, save_settings,
    scan_build_dir, select_profile as select_profile_in_settings, settings_file_path,
    target_build_info, AppSettings, BuildInfo, NewsCatalog, Profile, ScannedBuild,
};
use tauri::{Manager, State};

/// Shared launcher state managed by Tauri.
struct AppState {
    settings_path: PathBuf,
    settings: Mutex<AppSettings>,
    running: Mutex<HashMap<String, Child>>,
}

impl AppState {
    /// Drops processes that have already exited and returns the still-running
    /// profile ids.
    fn harvest_running(&self) -> Vec<String> {
        let mut running = lock(&self.running);
        running.retain(|_, child| matches!(child.try_wait(), Ok(None)));
        let mut ids: Vec<String> = running.keys().cloned().collect();
        ids.sort();
        ids
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Serialised view of the launcher state returned to the UI.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LauncherSnapshot {
    target: BuildInfo,
    settings: AppSettings,
    running: Vec<String>,
    settings_path: String,
    app_version: String,
}

/// Result of a successful launch.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LaunchResult {
    snapshot: LauncherSnapshot,
    pid: u32,
    executable: PathBuf,
    args: Vec<String>,
}

fn snapshot(state: &AppState) -> LauncherSnapshot {
    let running = state.harvest_running();
    let settings = lock(&state.settings).clone();
    LauncherSnapshot {
        target: target_build_info(),
        settings,
        running,
        settings_path: state.settings_path.to_string_lossy().into_owned(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

fn persist(state: &AppState, settings: &AppSettings) -> Result<(), String> {
    save_settings(&state.settings_path, settings)
        .map_err(|error| format!("Nem sikerült menteni a beállításokat: {error}"))
}

fn profile_index(settings: &AppSettings, id: &str) -> Result<usize, String> {
    settings
        .profiles
        .iter()
        .position(|profile| profile.id == id)
        .ok_or_else(|| "A profil nem található.".to_string())
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> LauncherSnapshot {
    snapshot(&state)
}

#[tauri::command]
fn scan_path(path: String) -> Result<ScannedBuild, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Add meg a Fortnite mappájának útvonalát.".to_string());
    }
    scan_build_dir(Path::new(trimmed)).map_err(|error| error.to_string())
}

#[tauri::command]
fn add_profile(
    state: State<'_, AppState>,
    name: String,
    path: String,
) -> Result<LauncherSnapshot, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Add meg a Fortnite mappájának útvonalát.".to_string());
    }
    let mut settings = lock(&state.settings);
    add_profile_to_settings(&mut settings, &name, Path::new(trimmed))?;
    persist(&state, &settings)?;
    drop(settings);
    Ok(snapshot(&state))
}

#[tauri::command]
fn update_profile(
    state: State<'_, AppState>,
    id: String,
    name: String,
    extra_args: String,
) -> Result<LauncherSnapshot, String> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err("A profil neve nem lehet üres.".to_string());
    }
    let mut settings = lock(&state.settings);
    let index = profile_index(&settings, &id)?;
    settings.profiles[index].name = trimmed_name.to_string();
    settings.profiles[index].extra_args = extra_args.trim().to_string();
    persist(&state, &settings)?;
    drop(settings);
    Ok(snapshot(&state))
}

#[tauri::command]
fn rescan_profile(state: State<'_, AppState>, id: String) -> Result<LauncherSnapshot, String> {
    let mut settings = lock(&state.settings);
    let index = profile_index(&settings, &id)?;
    if settings.profiles[index].refresh().is_err() {
        let profile = &mut settings.profiles[index];
        profile.executable = None;
        profile.build_id = None;
        profile.is_target = false;
    }
    persist(&state, &settings)?;
    drop(settings);
    Ok(snapshot(&state))
}

#[tauri::command]
fn remove_profile(state: State<'_, AppState>, id: String) -> Result<LauncherSnapshot, String> {
    if lock(&state.running).contains_key(&id) {
        return Err("A profil fut, előbb állítsd le a játékot.".to_string());
    }
    let mut settings = lock(&state.settings);
    remove_profile_from_settings(&mut settings, &id)?;
    persist(&state, &settings)?;
    drop(settings);
    Ok(snapshot(&state))
}

#[tauri::command]
fn select_profile(state: State<'_, AppState>, id: String) -> Result<LauncherSnapshot, String> {
    let mut settings = lock(&state.settings);
    select_profile_in_settings(&mut settings, &id)?;
    persist(&state, &settings)?;
    drop(settings);
    Ok(snapshot(&state))
}

#[tauri::command]
fn launch_profile(state: State<'_, AppState>, id: String) -> Result<LaunchResult, String> {
    if lock(&state.running).contains_key(&id) {
        return Err("Ez a profil már fut.".to_string());
    }

    let profile: Profile = {
        let mut settings = lock(&state.settings);
        let index = profile_index(&settings, &id)?;
        // Re-scan before launching so a moved executable or renamed folder is
        // picked up automatically.
        if settings.profiles[index].refresh().is_err() {
            let entry = &mut settings.profiles[index];
            entry.executable = None;
            entry.build_id = None;
            entry.is_target = false;
        }
        persist(&state, &settings)?;
        settings.profiles[index].clone()
    };

    let (child, executable, args) = launch_profile_process(&profile)?;
    let pid = child.id();
    lock(&state.running).insert(id, child);

    Ok(LaunchResult {
        snapshot: snapshot(&state),
        pid,
        executable,
        args,
    })
}

#[tauri::command]
fn stop_profile(state: State<'_, AppState>, id: String) -> Result<LauncherSnapshot, String> {
    let child = lock(&state.running).remove(&id);
    let Some(mut child) = child else {
        return Err("Ez a profil éppen nem fut.".to_string());
    };
    let _ = child.kill();
    let _ = child.wait();
    Ok(snapshot(&state))
}

#[tauri::command]
fn get_running_profiles(state: State<'_, AppState>) -> Vec<String> {
    state.harvest_running()
}

/// A launcherbe égetett hírkatalógus (`web/content/news.json`), akkor kell,
/// ha a Starless API éppen nem érhető el.
#[tauri::command]
fn get_fallback_news() -> NewsCatalog {
    news_catalog().clone()
}

/// Starts the Tauri application.
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            let settings_path = settings_file_path(&config_dir);
            let settings = load_settings(&settings_path);
            app.manage(AppState {
                settings_path,
                settings: Mutex::new(settings),
                running: Mutex::new(HashMap::new()),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_running_profiles,
            get_fallback_news,
            scan_path,
            add_profile,
            update_profile,
            rescan_profile,
            remove_profile,
            select_profile,
            launch_profile,
            stop_profile
        ])
        .run(tauri::generate_context!())
        .expect("Nem sikerült elindítani a Starless Launchert");
}
