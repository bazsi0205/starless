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
    add_profile as add_profile_to_settings, detect_kit_dir, ensure_kit_ready,
    launch_profile as launch_profile_process, launch_profile_with_kit, load_settings, local_status,
    news_catalog, remove_profile as remove_profile_from_settings, save_settings, scan_build_dir,
    select_profile as select_profile_in_settings, settings_file_path,
    start_local_backend as start_local_services, stop_local_backend as stop_local_services,
    target_build_info, AppSettings, BuildInfo, LocalKit, LocalSettings, LocalStatus, NewsCatalog,
    ScannedBuild, DEFAULT_INJECT_DELAY, GAME_EXECUTABLE_NAME,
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

/// Details about the "Starless Local" part of a launch: which kit was used,
/// what the backend start did and which DLLs were injected.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocalLaunchInfo {
    kit_path: PathBuf,
    backend_steps: Vec<String>,
    injected: Vec<String>,
    inject_error: Option<String>,
}

/// Result of a successful launch.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LaunchResult {
    snapshot: LauncherSnapshot,
    pid: u32,
    executable: PathBuf,
    args: Vec<String>,
    /// Present when the launch went through the "Starless Local" kit.
    local: Option<LocalLaunchInfo>,
}

/// Result of a local backend start/stop action: log lines and fresh status.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocalActionReport {
    status: LocalStatus,
    steps: Vec<String>,
}

/// Resolves the kit folder from the saved settings or auto-detection
/// (`STARLESS_B1_ROOT` or a `starless-b1` folder next to the repository).
fn resolve_local_kit(local: &LocalSettings) -> Option<LocalKit> {
    match &local.kit_path {
        Some(path) if !path.as_os_str().is_empty() => Some(LocalKit::new(path)),
        _ => detect_kit_dir().map(LocalKit::new),
    }
}

fn require_local_kit(local: &LocalSettings) -> Result<LocalKit, String> {
    resolve_local_kit(local).ok_or_else(|| {
        "Nem található a Starless Local készlet (starless-b1). Válaszd ki a készlet mappáját a Starless Local kártyán, vagy állítsd be a STARLESS_B1_ROOT környezeti változót.".to_string()
    })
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
async fn get_local_status(state: State<'_, AppState>) -> Result<LocalStatus, String> {
    let local = lock(&state.settings).local.clone();
    let kit_root = resolve_local_kit(&local).map(|kit| kit.root().to_path_buf());
    let with_client = local.with_client;
    // Port probes can wait on a slow/odd listener; keep them off the async workers.
    tauri::async_runtime::spawn_blocking(move || local_status(kit_root.as_deref(), with_client))
        .await
        .map_err(|error| {
            format!("A helyi szerver állapotának lekérdezése nem fejeződött be: {error}")
        })
}

#[tauri::command]
fn set_local_settings(
    state: State<'_, AppState>,
    enabled: bool,
    kit_path: Option<String>,
    with_client: bool,
) -> Result<LauncherSnapshot, String> {
    let trimmed = kit_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty());
    let mut settings = lock(&state.settings);
    settings.local = LocalSettings {
        enabled,
        kit_path: trimmed.map(PathBuf::from),
        with_client,
    };
    persist(&state, &settings)?;
    drop(settings);
    Ok(snapshot(&state))
}

#[tauri::command]
async fn start_local_backend(state: State<'_, AppState>) -> Result<LocalActionReport, String> {
    let local = lock(&state.settings).local.clone();
    let kit = require_local_kit(&local)?;
    let kit_for_work = kit.clone();
    let steps = tauri::async_runtime::spawn_blocking(move || {
        start_local_services(&kit_for_work).map(|report| report.steps)
    })
    .await
    .map_err(|error| format!("A helyi szerver indítása nem fejeződött be: {error}"))?
    .map_err(|error| error.to_string())?;
    Ok(LocalActionReport {
        status: local_status(Some(kit.root()), local.with_client),
        steps,
    })
}

#[tauri::command]
async fn stop_local_backend(state: State<'_, AppState>) -> Result<LocalActionReport, String> {
    let local = lock(&state.settings).local.clone();
    let kit = require_local_kit(&local)?;
    let kit_for_work = kit.clone();
    let steps = tauri::async_runtime::spawn_blocking(move || {
        stop_local_services(&kit_for_work).map(|report| report.steps)
    })
    .await
    .map_err(|error| format!("A helyi szerver leállítása nem fejeződött be: {error}"))?
    .map_err(|error| error.to_string())?;
    Ok(LocalActionReport {
        status: local_status(Some(kit.root()), local.with_client),
        steps,
    })
}

#[tauri::command]
async fn launch_profile(state: State<'_, AppState>, id: String) -> Result<LaunchResult, String> {
    if lock(&state.running).contains_key(&id) {
        return Err("Ez a profil már fut.".to_string());
    }

    let (profile, local) = {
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
        (settings.profiles[index].clone(), settings.local.clone())
    };

    if local.enabled {
        // Do not start the backend for a launch that cannot happen anyway.
        if profile.resolved_executable().is_none() {
            return Err(format!(
                "Nem található a játék futtatható fájlja ({GAME_EXECUTABLE_NAME}). Ellenőrizd a mappa tartalmát, vagy frissítsd a profilt."
            ));
        }
        let kit = require_local_kit(&local)?;
        ensure_kit_ready(&kit, local.with_client).map_err(|error| error.to_string())?;

        let kit_for_work = kit.clone();
        let profile_for_work = profile.clone();
        let with_client = local.with_client;
        let (backend_steps, launch) = tauri::async_runtime::spawn_blocking(move || {
            let backend = start_local_services(&kit_for_work).map_err(|error| error.to_string())?;
            let launch = launch_profile_with_kit(
                &profile_for_work,
                &kit_for_work,
                with_client,
                DEFAULT_INJECT_DELAY,
            )?;
            Ok::<_, String>((backend.steps, launch))
        })
        .await
        .map_err(|error| format!("A játék indítása nem fejeződött be: {error}"))??;

        let mut running = lock(&state.running);
        if running.contains_key(&id) {
            drop(running);
            let mut child = launch.child;
            let _ = child.kill();
            let _ = child.wait();
            return Err("Ez a profil már fut.".to_string());
        }
        running.insert(id, launch.child);
        drop(running);

        let local_info = LocalLaunchInfo {
            kit_path: kit.root().to_path_buf(),
            backend_steps,
            injected: launch
                .injected
                .iter()
                .map(|report| report.dll.to_string_lossy().into_owned())
                .collect(),
            inject_error: launch.inject_error.map(|error| error.to_string()),
        };

        return Ok(LaunchResult {
            snapshot: snapshot(&state),
            pid: launch.pid,
            executable: launch.executable,
            args: launch.args,
            local: Some(local_info),
        });
    }

    let (child, executable, args) = launch_profile_process(&profile)?;
    let pid = child.id();
    let mut running = lock(&state.running);
    if running.contains_key(&id) {
        drop(running);
        let mut child = child;
        let _ = child.kill();
        let _ = child.wait();
        return Err("Ez a profil már fut.".to_string());
    }
    running.insert(id, child);
    drop(running);

    Ok(LaunchResult {
        snapshot: snapshot(&state),
        pid,
        executable,
        args,
        local: None,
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
            stop_profile,
            get_local_status,
            set_local_settings,
            start_local_backend,
            stop_local_backend
        ])
        .run(tauri::generate_context!())
        .expect("Nem sikerült elindítani a Starless Launchert");
}
