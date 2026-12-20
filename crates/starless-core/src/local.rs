//! "Starless Local": the B1 local server kit (MongoDB + Reload Backend and
//! the DLLs in `dist\`) and one-click launching with DLL injection.
//!
//! The kit lives outside the repository (by default in a `starless-b1` folder
//! next to it) and is laid out by `tools\b1\starless-b1.ps1`. This module
//! starts and stops its services directly - without PowerShell and without
//! console windows - using the same folders, log files and PID files, so
//! `tools\b1\b1.cmd status` / `stop` keep working for services started from
//! the launcher (the backend PID may then be `node.exe` instead of the
//! `cmd.exe` wrapper used by the script).
//!
//! Process control is only implemented on Windows; everywhere else the
//! module still compiles and returns [`LocalError::UnsupportedPlatform`]
//! after validating the kit paths.

use std::fmt;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::{
    inject_dll, kit_dll_paths, launch_executable, resolve_dll_path, split_args, InjectError,
    InjectionReport, Profile, GAME_EXECUTABLE_NAME, KIT_CLIENT_DLL, KIT_DLLS,
};

/// TCP port of the kit's MongoDB instance.
pub const LOCAL_MONGODB_PORT: u16 = 27017;
/// HTTP port of the Reload Backend (Tellurium's backend URL).
pub const LOCAL_BACKEND_PORT: u16 = 3551;
/// XMPP + matchmaker port used by the Reload Backend.
pub const LOCAL_XMPP_PORT: u16 = 80;
/// Health endpoint polled on the Reload Backend.
pub const LOCAL_HEALTH_PATH: &str = "/unknown";
/// Environment variable overriding the kit folder (same as `tools\b1`).
pub const ENV_KIT_ROOT: &str = "STARLESS_B1_ROOT";
/// Default kit folder name looked up next to the repository.
pub const DEFAULT_KIT_DIR_NAME: &str = "starless-b1";

/// How long MongoDB may take to open its port.
pub const MONGODB_START_TIMEOUT: Duration = Duration::from_secs(20);
/// How long the Reload Backend may take to become healthy.
pub const BACKEND_START_TIMEOUT: Duration = Duration::from_secs(25);
/// Delay between spawning the game and injecting the first DLL.
pub const DEFAULT_INJECT_DELAY: Duration = Duration::from_millis(2000);

const PORT_PROBE_TIMEOUT: Duration = Duration::from_millis(600);
const HEALTH_READ_TIMEOUT: Duration = Duration::from_millis(1500);
// Only the Windows service control loop polls services and tails logs itself.
#[cfg(windows)]
const SERVICE_POLL_INTERVAL: Duration = Duration::from_millis(250);
#[cfg(windows)]
const LOG_TAIL_LINES: usize = 12;
const LOG_TAIL_MAX_BYTES: u64 = 32 * 1024;
const MONGOD_NAMES: &[&str] = &["mongod.exe"];
const BACKEND_NAMES: &[&str] = &["cmd.exe", "node.exe"];

/// "Starless Local" options persisted in the launcher settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LocalSettings {
    /// Start the local backend before launching and inject the kit DLLs.
    pub enabled: bool,
    /// Explicit kit folder; `None` lets the launcher auto-detect it.
    pub kit_path: Option<PathBuf>,
    /// Also inject the optional `ErbiumClient.dll`.
    pub with_client: bool,
}

/// A Starless B1 kit folder and the paths derived from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalKit {
    root: PathBuf,
}

impl LocalKit {
    /// Wraps a kit folder; the folder is validated lazily.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Kit root folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `components\` folder.
    pub fn components_dir(&self) -> PathBuf {
        self.root.join("components")
    }

    /// Portable MongoDB executable.
    pub fn mongod_exe(&self) -> PathBuf {
        self.components_dir()
            .join("mongodb")
            .join("bin")
            .join("mongod.exe")
    }

    /// Portable Node.js 22 runtime used for the Reload Backend.
    pub fn node_exe(&self) -> PathBuf {
        self.components_dir().join("node22").join("node.exe")
    }

    /// Reload Backend source/install folder.
    pub fn reload_dir(&self) -> PathBuf {
        self.components_dir().join("reload-backend")
    }

    /// Folder with the built kit DLLs (`Tellurium.dll`, `Erbium.dll`, ...).
    pub fn dist_dir(&self) -> PathBuf {
        self.root.join("dist")
    }

    /// MongoDB data folder.
    pub fn data_dir(&self) -> PathBuf {
        self.root.join("data").join("mongodb")
    }

    /// Log folder.
    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    /// PID file folder.
    pub fn run_dir(&self) -> PathBuf {
        self.root.join("run")
    }

    /// MongoDB log file.
    pub fn mongod_log_path(&self) -> PathBuf {
        self.logs_dir().join("mongod.log")
    }

    /// Reload Backend stdout log file.
    pub fn backend_out_log_path(&self) -> PathBuf {
        self.logs_dir().join("backend.out.log")
    }

    /// Reload Backend stderr log file.
    pub fn backend_err_log_path(&self) -> PathBuf {
        self.logs_dir().join("backend.err.log")
    }

    /// PID file of MongoDB.
    pub fn mongod_pid_path(&self) -> PathBuf {
        self.run_dir().join("mongod.pid")
    }

    /// PID file of the Reload Backend.
    pub fn backend_pid_path(&self) -> PathBuf {
        self.run_dir().join("backend.pid")
    }

    /// Lists the pieces required to start the backend services.
    pub fn missing_backend_components(&self) -> Vec<String> {
        let mut missing = Vec::new();
        if !self.mongod_exe().is_file() {
            missing.push("MongoDB (components\\mongodb\\bin\\mongod.exe)".to_string());
        }
        if !self.node_exe().is_file() {
            missing.push("Node.js 22 (components\\node22\\node.exe)".to_string());
        }
        if !self.reload_dir().join("index.js").is_file() {
            missing.push("Reload Backend (components\\reload-backend\\index.js)".to_string());
        }
        missing
    }

    /// Lists every piece needed for a "Starless Local" launch: backend files
    /// and the DLLs in `dist\` (with the optional client DLL when requested).
    pub fn missing_components(&self, with_client: bool) -> Vec<String> {
        let mut missing = self.missing_backend_components();
        for name in KIT_DLLS {
            if !self.dist_dir().join(name).is_file() {
                missing.push(format!("{name} (dist\\{name})"));
            }
        }
        if with_client && !self.dist_dir().join(KIT_CLIENT_DLL).is_file() {
            missing.push(format!("{KIT_CLIENT_DLL} (dist\\{KIT_CLIENT_DLL})"));
        }
        missing
    }

    /// `true` if the kit folder exists and contains everything for a launch.
    pub fn is_ready(&self, with_client: bool) -> bool {
        self.root.is_dir() && self.missing_components(with_client).is_empty()
    }

    /// `true` if the kit folder exists and the backend can be started.
    pub fn is_backend_ready(&self) -> bool {
        self.root.is_dir() && self.missing_backend_components().is_empty()
    }
}

/// Validates that `kit` exists and contains everything for a launch.
pub fn ensure_kit_ready(kit: &LocalKit, with_client: bool) -> Result<(), LocalError> {
    if !kit.root().is_dir() {
        return Err(LocalError::KitNotFound(kit.root().to_path_buf()));
    }
    let missing = kit.missing_components(with_client);
    if !missing.is_empty() {
        return Err(LocalError::MissingComponents(missing));
    }
    Ok(())
}

/// Tries to find the kit folder without configuration: first the
/// `STARLESS_B1_ROOT` environment variable, then a `starless-b1` sibling of
/// any ancestor of the running executable or the working directory.
pub fn detect_kit_dir() -> Option<PathBuf> {
    if let Some(value) = std::env::var_os(ENV_KIT_ROOT) {
        if !value.is_empty() {
            let path = PathBuf::from(value);
            if path.is_dir() {
                return Some(path);
            }
        }
    }

    let mut starts: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            starts.push(dir.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    for start in starts {
        for ancestor in start.ancestors().take(8) {
            let candidate = ancestor.join(DEFAULT_KIT_DIR_NAME);
            if looks_like_kit(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

fn looks_like_kit(path: &Path) -> bool {
    path.is_dir()
        && (path.join("components").is_dir()
            || path.join("dist").is_dir()
            || path.join("run").is_dir())
}

/// Current on-disk and runtime state of the local kit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalStatus {
    /// Kit folder that was inspected (configured or auto-detected).
    pub kit_path: Option<PathBuf>,
    /// Whether that folder exists.
    pub kit_exists: bool,
    /// Whether every file required for a launch is present.
    pub ready: bool,
    /// Whether the files required to start the backend services are present.
    pub backend_ready: bool,
    /// Human-readable list of missing pieces.
    pub missing: Vec<String>,
    /// MongoDB accepts connections on `127.0.0.1:27017`.
    pub mongodb_running: bool,
    /// The Reload Backend HTTP port is open.
    pub backend_port_open: bool,
    /// The Reload Backend answered `200` on `/unknown`.
    pub backend_healthy: bool,
    /// XMPP/matchmaker (port 80) accepts connections.
    pub xmpp_port_open: bool,
    /// MongoDB is up and the Reload Backend is healthy.
    pub services_running: bool,
    /// PID of the kit-tracked MongoDB process, if alive.
    pub mongod_pid: Option<u32>,
    /// PID of the kit-tracked Reload Backend process, if alive.
    pub backend_pid: Option<u32>,
}

/// Collects the current state of the kit at `kit_path`.
pub fn local_status(kit_path: Option<&Path>, with_client: bool) -> LocalStatus {
    let kit = kit_path.map(LocalKit::new);
    let kit_exists = kit_path.is_some_and(Path::is_dir);
    let missing = kit
        .as_ref()
        .map(|kit| kit.missing_components(with_client))
        .unwrap_or_default();
    let mongodb_running = tcp_port_open(LOCAL_MONGODB_PORT);
    let backend_port_open = tcp_port_open(LOCAL_BACKEND_PORT);
    let backend_healthy = backend_port_open && backend_is_healthy();
    let xmpp_port_open = tcp_port_open(LOCAL_XMPP_PORT);
    let mongod_pid = kit
        .as_ref()
        .and_then(|kit| tracked_process(&kit.mongod_pid_path(), MONGOD_NAMES));
    let backend_pid = kit
        .as_ref()
        .and_then(|kit| tracked_process(&kit.backend_pid_path(), BACKEND_NAMES));

    LocalStatus {
        kit_path: kit_path.map(Path::to_path_buf),
        kit_exists,
        ready: kit_exists && missing.is_empty(),
        backend_ready: kit_exists && kit.as_ref().is_some_and(LocalKit::is_backend_ready),
        missing,
        mongodb_running,
        backend_port_open,
        backend_healthy,
        xmpp_port_open,
        services_running: mongodb_running && backend_healthy,
        mongod_pid,
        backend_pid,
    }
}

/// Result of starting the local services.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalStartReport {
    /// Human-readable log lines describing what happened.
    pub steps: Vec<String>,
    /// Whether this call spawned MongoDB.
    pub mongodb_started: bool,
    /// Whether this call spawned the Reload Backend.
    pub backend_started: bool,
    /// PID of MongoDB (new or already tracked).
    pub mongod_pid: Option<u32>,
    /// PID of the Reload Backend (new or already tracked).
    pub backend_pid: Option<u32>,
}

/// Result of stopping the local services.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalStopReport {
    /// Human-readable log lines describing what happened.
    pub steps: Vec<String>,
}

/// Errors produced while managing the local kit or launching through it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalError {
    /// Local service control is only implemented on Windows.
    UnsupportedPlatform,
    /// The kit folder does not exist.
    KitNotFound(PathBuf),
    /// Required files are missing from the kit.
    MissingComponents(Vec<String>),
    /// A port needed by the Reload Backend is taken by another program.
    PortInUse {
        /// Conflicting TCP port.
        port: u16,
    },
    /// The backend port is open but the process does not answer health checks.
    BackendUnresponsive {
        /// Conflicting TCP port.
        port: u16,
    },
    /// Spawning a service process failed.
    SpawnFailed {
        /// Service label (`MongoDB`, `Reload Backend`).
        service: &'static str,
        /// Underlying error description.
        message: String,
    },
    /// A service did not become ready (exited early or timed out).
    StartFailed {
        /// Service label (`MongoDB`, `Reload Backend`).
        service: &'static str,
        /// What went wrong.
        reason: String,
        /// Log file to inspect for details.
        log_path: PathBuf,
        /// Last lines of that log file (may be empty).
        log_tail: String,
    },
    /// Stopping a tracked process failed.
    StopFailed {
        /// Underlying error description.
        message: String,
    },
}

impl fmt::Display for LocalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LocalError::UnsupportedPlatform => {
                write!(f, "A helyi szerver kezelése csak Windows alatt működik.")
            }
            LocalError::KitNotFound(path) => {
                write!(
                    f,
                    "A B1 készlet mappája nem található: {}",
                    path.display()
                )
            }
            LocalError::MissingComponents(missing) => write!(
                f,
                "A B1 készlet hiányos. Hiányzik: {}. Futtasd a tools\\b1\\b1.cmd setup parancsot, vagy válaszd ki a megfelelő készletmappát.",
                missing.join(", ")
            ),
            LocalError::PortInUse { port } => write!(
                f,
                "A(z) {port} portot már más program használja, ezért a Reload Backend nem indítható. Szabadítsd fel a portot (80-as portnál pl. IIS vagy World Wide Web Publishing), majd próbáld újra."
            ),
            LocalError::BackendUnresponsive { port } => write!(
                f,
                "A(z) {port} port foglalt, de a Reload Backend nem válaszol rajta (esetleg egy korábbi példány beragadt). Zárd be a folyamatot, majd próbáld újra."
            ),
            LocalError::SpawnFailed { service, message } => {
                write!(f, "{service} indítása sikertelen: {message}")
            }
            LocalError::StartFailed {
                service,
                reason,
                log_path,
                log_tail,
            } => {
                write!(f, "{service} nem indult el: {reason}. Napló: {}", log_path.display())?;
                if !log_tail.trim().is_empty() {
                    write!(f, "\n--- utolsó naplósorok ---\n{log_tail}")?;
                }
                Ok(())
            }
            LocalError::StopFailed { message } => {
                write!(
                    f,
                    "A helyi szolgáltatások leállítása sikertelen: {message}"
                )
            }
        }
    }
}

impl std::error::Error for LocalError {}

/// Starts MongoDB and the Reload Backend from `kit` (idempotent: services
/// that already run are left alone).
pub fn start_local_backend(kit: &LocalKit) -> Result<LocalStartReport, LocalError> {
    if !kit.root().is_dir() {
        return Err(LocalError::KitNotFound(kit.root().to_path_buf()));
    }
    let missing = kit.missing_backend_components();
    if !missing.is_empty() {
        return Err(LocalError::MissingComponents(missing));
    }
    platform::start_local_backend(kit)
}

/// Stops the services tracked by the kit's PID files (whether they were
/// started by this module, the launcher or `tools\b1\b1.cmd`).
pub fn stop_local_backend(kit: &LocalKit) -> Result<LocalStopReport, LocalError> {
    if !kit.root().is_dir() {
        return Err(LocalError::KitNotFound(kit.root().to_path_buf()));
    }
    platform::stop_local_backend(kit)
}

/// Returns `true` if `127.0.0.1:port` accepts a TCP connection.
pub fn tcp_port_open(port: u16) -> bool {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&address, PORT_PROBE_TIMEOUT).is_ok()
}

/// Returns `true` if the Reload Backend answers HTTP `200` on `/unknown`.
pub fn backend_is_healthy() -> bool {
    http_ok(
        SocketAddr::from(([127, 0, 0, 1], LOCAL_BACKEND_PORT)),
        LOCAL_HEALTH_PATH,
    )
}

fn http_ok(address: SocketAddr, path: &str) -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(&address, PORT_PROBE_TIMEOUT) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(HEALTH_READ_TIMEOUT));
    let _ = stream.set_write_timeout(Some(HEALTH_READ_TIMEOUT));
    let request = format!("GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }

    // Only the status line is needed; read until the first CRLF.
    let mut buffer = [0u8; 128];
    let mut filled = 0;
    while filled < buffer.len() {
        match stream.read(&mut buffer[filled..]) {
            Ok(0) => break,
            Ok(read) => {
                filled += read;
                if buffer[..filled].windows(2).any(|pair| pair == b"\r\n") {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let head = String::from_utf8_lossy(&buffer[..filled]);
    let status_line = head.lines().next().unwrap_or("");
    let mut parts = status_line.split_whitespace();
    let version = parts.next().unwrap_or("");
    let code = parts.next().unwrap_or("");
    version.starts_with("HTTP/1.") && code == "200"
}

fn read_pid_file(path: &Path) -> Option<u32> {
    let text = fs::read_to_string(path).ok()?;
    match text.trim().parse::<u32>() {
        Ok(pid) if pid != 0 => Some(pid),
        _ => None,
    }
}

#[cfg(any(windows, test))]
fn write_pid_file(path: &Path, pid: u32) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, format!("{pid}\n"))
}

fn tracked_process(pid_file: &Path, expected_names: &[&str]) -> Option<u32> {
    let pid = read_pid_file(pid_file)?;
    let image = process_image_name(pid)?;
    expected_names
        .iter()
        .any(|name| image.eq_ignore_ascii_case(name))
        .then_some(pid)
}

/// Returns the last `max_lines` lines of a text file (empty if unreadable).
pub fn tail_lines(path: &Path, max_lines: usize) -> String {
    let Ok(metadata) = fs::metadata(path) else {
        return String::new();
    };
    let length = metadata.len();
    let skip_bytes = length.saturating_sub(LOG_TAIL_MAX_BYTES);
    let Ok(mut file) = fs::File::open(path) else {
        return String::new();
    };
    if skip_bytes > 0 {
        use std::io::{Seek, SeekFrom};
        if file.seek(SeekFrom::Start(skip_bytes)).is_err() {
            return String::new();
        }
    }
    let mut bytes = Vec::new();
    if file.read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<&str> = text.lines().collect();
    if skip_bytes > 0 && !lines.is_empty() {
        // The first line was probably cut in the middle.
        lines.remove(0);
    }
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

/// One launched game process with the kit DLLs injected into it.
pub struct LocalLaunch {
    /// Running game process.
    pub child: Child,
    /// Process identifier of the game.
    pub pid: u32,
    /// Game executable that was started.
    pub executable: PathBuf,
    /// Arguments passed to the game.
    pub args: Vec<String>,
    /// Resolved DLL paths that were to be injected, in order.
    pub dlls: Vec<PathBuf>,
    /// DLLs that were injected successfully before any error.
    pub injected: Vec<InjectionReport>,
    /// Error that stopped the injection chain, if any.
    pub inject_error: Option<InjectError>,
}

/// Launches `profile` and injects the kit DLLs into the new process.
///
/// Every DLL path is validated *before* the game is spawned, so a missing
/// DLL does not leave a game running without its local-server modules. If
/// the game exits during the start delay an error is returned instead. An
/// injection error after the launch is reported in [`LocalLaunch`] rather
/// than discarding the running process.
pub fn launch_profile_with_kit(
    profile: &Profile,
    kit: &LocalKit,
    with_client: bool,
    inject_delay: Duration,
) -> Result<LocalLaunch, String> {
    let dlls: Vec<PathBuf> = kit_dll_paths(&kit.dist_dir(), with_client)
        .iter()
        .map(|path| resolve_dll_path(path))
        .collect::<Result<Vec<_>, InjectError>>()
        .map_err(|error| error.to_string())?;

    let executable = profile.resolved_executable().ok_or_else(|| {
        format!(
            "Nem található a játék futtatható fájlja ({GAME_EXECUTABLE_NAME}). Ellenőrizd a mappa tartalmát, vagy frissítsd a profilt."
        )
    })?;
    let args = split_args(&profile.extra_args);
    let mut child = launch_executable(&executable, &args)
        .map_err(|error| format!("Nem sikerült elindítani a játékot: {error}"))?;
    let pid = child.id();

    // Let the game initialise its loader, but notice an immediate exit.
    let deadline = Instant::now().checked_add(inject_delay);
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!(
                "A játék azonnal kilépett az indulás után ({status})."
            ));
        }
        let now = Instant::now();
        let Some(deadline) = deadline else { break };
        if now >= deadline {
            break;
        }
        std::thread::sleep((deadline - now).min(Duration::from_millis(100)));
    }

    let mut injected = Vec::new();
    let mut inject_error = None;
    for dll in &dlls {
        match inject_dll(pid, dll) {
            Ok(report) => injected.push(report),
            Err(error) => {
                inject_error = Some(error);
                break;
            }
        }
    }

    Ok(LocalLaunch {
        child,
        pid,
        executable,
        args,
        dlls,
        injected,
        inject_error,
    })
}

#[cfg(windows)]
mod platform {
    use std::ffi::{c_void, OsString};
    use std::fs::{File, OpenOptions};
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::ptr;

    use windows_sys::Win32::Foundation::{
        CloseHandle, SetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT, WAIT_OBJECT_0,
    };
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess,
        InitializeProcThreadAttributeList, TerminateProcess, UpdateProcThreadAttribute,
        WaitForSingleObject, EXTENDED_STARTUPINFO_PRESENT, PROCESS_INFORMATION,
        PROC_THREAD_ATTRIBUTE_HANDLE_LIST, STARTF_USESTDHANDLES, STARTUPINFOEXW,
    };

    use super::*;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    /// A spawned service process. The process keeps running when this value
    /// (and its handle) is dropped; only the handle is closed.
    struct ServiceProcess {
        handle: HANDLE,
        pid: u32,
    }

    impl ServiceProcess {
        fn id(&self) -> u32 {
            self.pid
        }

        /// Returns the exit code once the process has exited.
        fn exited(&self) -> Option<u32> {
            // SAFETY: `self.handle` is a valid open process handle.
            let wait = unsafe { WaitForSingleObject(self.handle, 0) };
            if wait != WAIT_OBJECT_0 {
                return None;
            }
            let mut code = 0u32;
            // SAFETY: `self.handle` is valid and `code` is writable.
            let ok = unsafe { GetExitCodeProcess(self.handle, &mut code) };
            Some(if ok != 0 { code } else { 0 })
        }

        fn terminate(&self) {
            // SAFETY: `self.handle` is a valid process handle owned by us.
            unsafe {
                TerminateProcess(self.handle, 1);
                WaitForSingleObject(self.handle, 5000);
            }
        }
    }

    impl Drop for ServiceProcess {
        fn drop(&mut self) {
            // SAFETY: the handle is owned by this value and closed once.
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }

    fn open_null_input() -> std::io::Result<File> {
        OpenOptions::new().read(true).open("NUL")
    }

    fn open_null_output() -> std::io::Result<File> {
        OpenOptions::new().write(true).open("NUL")
    }

    fn spawn_service_with_nulls(
        exe: &Path,
        args: &[OsString],
        cwd: &Path,
    ) -> std::io::Result<ServiceProcess> {
        let stdin = open_null_input()?;
        let stdout = open_null_output()?;
        let stderr = open_null_output()?;
        spawn_service(exe, args, cwd, stdin, stdout, stderr)
    }

    fn to_wide(value: &std::ffi::OsStr) -> Vec<u16> {
        value.encode_wide().chain(std::iter::once(0)).collect()
    }

    /// Appends one argument to a Windows command line using the quoting
    /// rules `CommandLineToArgvW` / the CRT parse.
    fn append_quoted_arg(command_line: &mut Vec<u16>, arg: &std::ffi::OsStr) {
        let bs = u16::from(b'\\');
        let quote = u16::from(b'"');
        let units: Vec<u16> = arg.encode_wide().collect();
        let needs_quotes = units.is_empty()
            || units
                .iter()
                .any(|&unit| unit == u16::from(b' ') || unit == u16::from(b'\t') || unit == quote);
        if !needs_quotes {
            command_line.extend_from_slice(&units);
            return;
        }

        command_line.push(quote);
        let mut backslashes = 0usize;
        for &unit in &units {
            if unit == bs {
                backslashes += 1;
            } else if unit == quote {
                command_line.extend(std::iter::repeat(bs).take(backslashes + 1));
                command_line.push(quote);
                backslashes = 0;
            } else {
                command_line.extend(std::iter::repeat(bs).take(backslashes));
                backslashes = 0;
                command_line.push(unit);
            }
        }
        command_line.extend(std::iter::repeat(bs).take(backslashes * 2));
        command_line.push(quote);
    }

    fn build_command_line(exe: &Path, args: &[OsString]) -> Vec<u16> {
        let mut line = Vec::new();
        append_quoted_arg(&mut line, exe.as_os_str());
        for arg in args {
            line.push(u16::from(b' '));
            append_quoted_arg(&mut line, arg.as_os_str());
        }
        line.push(0);
        line
    }

    /// Spawns a hidden console process whose stdout/stderr are redirected to
    /// the given files (or NUL) and whose stdin reads from NUL.
    ///
    /// Unlike a plain `Command::spawn`, the child inherits *only* these three
    /// standard handles: `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` keeps the
    /// caller's pipes and other inheritable handles out of the long-running
    /// service, so piped callers (e.g. PowerShell capturing the CLI output)
    /// are not blocked until the service exits.
    fn spawn_service(
        exe: &Path,
        args: &[OsString],
        cwd: &Path,
        stdin: File,
        stdout: File,
        stderr: File,
    ) -> std::io::Result<ServiceProcess> {
        for file in [&stdin, &stdout, &stderr] {
            // SAFETY: `file` owns a valid handle; inheritable handles are
            // required for the explicit handle list below.
            let ok = unsafe {
                SetHandleInformation(
                    file.as_raw_handle() as HANDLE,
                    HANDLE_FLAG_INHERIT,
                    HANDLE_FLAG_INHERIT,
                )
            };
            if ok == 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
        let handle_list: [HANDLE; 3] = [
            stdin.as_raw_handle() as HANDLE,
            stdout.as_raw_handle() as HANDLE,
            stderr.as_raw_handle() as HANDLE,
        ];

        // Query the size of the attribute list, then allocate it with
        // pointer alignment (`usize` words) as the API requires.
        let mut attribute_size = 0usize;
        // SAFETY: a null list with a size pointer is how the API reports the
        // required buffer size.
        unsafe {
            InitializeProcThreadAttributeList(ptr::null_mut(), 1, 0, &mut attribute_size);
        }
        if attribute_size == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let attribute_words = attribute_size.div_ceil(size_of::<usize>());
        let mut attribute_storage = vec![0usize; attribute_words];
        let attribute_list = attribute_storage.as_mut_ptr().cast::<c_void>();
        // SAFETY: the buffer above is large enough and aligned.
        let initialized =
            unsafe { InitializeProcThreadAttributeList(attribute_list, 1, 0, &mut attribute_size) };
        if initialized == 0 {
            return Err(std::io::Error::last_os_error());
        }

        // SAFETY: `attribute_list` is initialized; `handle_list` is a valid
        // array of three inheritable handles that outlives the CreateProcessW
        // call below.
        let updated = unsafe {
            UpdateProcThreadAttribute(
                attribute_list,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                handle_list.as_ptr().cast::<c_void>(),
                size_of::<[HANDLE; 3]>(),
                ptr::null_mut(),
                ptr::null(),
            )
        };

        let result = if updated == 0 {
            Err(std::io::Error::last_os_error())
        } else {
            let exe_wide = to_wide(exe.as_os_str());
            let cwd_wide = to_wide(cwd.as_os_str());
            let mut command_line = build_command_line(exe, args);

            let mut startup = STARTUPINFOEXW::default();
            startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
            startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            startup.StartupInfo.hStdInput = handle_list[0];
            startup.StartupInfo.hStdOutput = handle_list[1];
            startup.StartupInfo.hStdError = handle_list[2];
            startup.lpAttributeList = attribute_list;
            let mut info = PROCESS_INFORMATION::default();

            // SAFETY: all pointers are valid for the duration of the call.
            // `bInheritHandles` is TRUE because the handle list only takes
            // effect together with explicit handle inheritance.
            let ok = unsafe {
                CreateProcessW(
                    exe_wide.as_ptr(),
                    command_line.as_mut_ptr(),
                    ptr::null(),
                    ptr::null(),
                    1,
                    CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT,
                    ptr::null(),
                    cwd_wide.as_ptr(),
                    &startup.StartupInfo,
                    &mut info,
                )
            };
            if ok == 0 {
                Err(std::io::Error::last_os_error())
            } else {
                // SAFETY: `info.hThread` is owned by this call and unused.
                unsafe {
                    CloseHandle(info.hThread);
                }
                Ok(ServiceProcess {
                    handle: info.hProcess,
                    pid: info.dwProcessId,
                })
            }
        };

        // SAFETY: `attribute_list` was initialised above.
        unsafe {
            DeleteProcThreadAttributeList(attribute_list);
        }
        // The child has its own inherited copies of the standard handles.
        drop((stdin, stdout, stderr));
        result
    }

    pub(super) fn start_local_backend(kit: &LocalKit) -> Result<LocalStartReport, LocalError> {
        let mut steps = Vec::new();
        let (mongod_pid, mongodb_started) = ensure_mongo(kit, &mut steps)?;
        let (backend_pid, backend_started) = ensure_backend(kit, &mut steps)?;
        Ok(LocalStartReport {
            steps,
            mongodb_started,
            backend_started,
            mongod_pid,
            backend_pid,
        })
    }

    pub(super) fn stop_local_backend(kit: &LocalKit) -> Result<LocalStopReport, LocalError> {
        let mut steps = Vec::new();
        stop_tracked(
            &kit.backend_pid_path(),
            BACKEND_NAMES,
            "Reload Backend",
            &mut steps,
        )?;
        stop_tracked(&kit.mongod_pid_path(), MONGOD_NAMES, "MongoDB", &mut steps)?;
        for port in [LOCAL_BACKEND_PORT, LOCAL_MONGODB_PORT, LOCAL_XMPP_PORT] {
            if !wait_port_closed(port, Duration::from_secs(4)) {
                steps.push(format!(
                    "Figyelem: a(z) {port} port továbbra is foglalt (más program használhatja)."
                ));
            }
        }
        Ok(LocalStopReport { steps })
    }

    pub(super) fn process_image_name(pid: u32) -> Option<String> {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;

        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
        };

        // SAFETY: plain Win32 call; the handle is checked and closed below.
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return None;
        }
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        // SAFETY: `handle` is valid and `buffer`/`length` describe a writable
        // UTF-16 buffer.
        let ok = unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut length) };
        // SAFETY: the handle came from OpenProcess and is owned here.
        unsafe {
            CloseHandle(handle);
        }
        if ok == 0 || length == 0 {
            return None;
        }
        let path = PathBuf::from(OsString::from_wide(&buffer[..length as usize]));
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
    }

    fn ensure_mongo(
        kit: &LocalKit,
        steps: &mut Vec<String>,
    ) -> Result<(Option<u32>, bool), LocalError> {
        if tcp_port_open(LOCAL_MONGODB_PORT) {
            steps.push(format!("MongoDB már fut (127.0.0.1:{LOCAL_MONGODB_PORT})."));
            return Ok((tracked_process(&kit.mongod_pid_path(), MONGOD_NAMES), false));
        }

        create_dir(&kit.data_dir(), "MongoDB")?;
        create_dir(&kit.logs_dir(), "MongoDB")?;
        create_dir(&kit.run_dir(), "MongoDB")?;

        let log_path = kit.mongod_log_path();
        let args: Vec<OsString> = vec![
            "--dbpath".into(),
            kit.data_dir().into_os_string(),
            "--bind_ip".into(),
            "127.0.0.1".into(),
            "--port".into(),
            LOCAL_MONGODB_PORT.to_string().into(),
            "--logpath".into(),
            log_path.clone().into_os_string(),
            "--logappend".into(),
        ];
        let process =
            spawn_service_with_nulls(&kit.mongod_exe(), &args, kit.root()).map_err(|error| {
                LocalError::SpawnFailed {
                    service: "MongoDB",
                    message: error.to_string(),
                }
            })?;
        let pid = process.id();
        if let Err(error) = write_pid_file(&kit.mongod_pid_path(), pid) {
            process.terminate();
            return Err(LocalError::SpawnFailed {
                service: "MongoDB",
                message: format!("nem sikerült a PID-fájl írása: {error}"),
            });
        }

        let deadline = Instant::now() + MONGODB_START_TIMEOUT;
        let result = loop {
            if tcp_port_open(LOCAL_MONGODB_PORT) {
                steps.push(format!(
                    "MongoDB elindult (PID {pid}, 127.0.0.1:{LOCAL_MONGODB_PORT})."
                ));
                break Ok((Some(pid), true));
            }
            if let Some(code) = process.exited() {
                break Err(start_failed(
                    "MongoDB",
                    format!("a folyamat kilépett (kilépési kód: {code})"),
                    &log_path,
                ));
            }
            if Instant::now() >= deadline {
                process.terminate();
                break Err(start_failed(
                    "MongoDB",
                    format!(
                        "{} másodpercen belül nem nyílt meg a(z) {LOCAL_MONGODB_PORT} port",
                        MONGODB_START_TIMEOUT.as_secs()
                    ),
                    &log_path,
                ));
            }
            std::thread::sleep(SERVICE_POLL_INTERVAL);
        };
        if result.is_err() {
            let _ = fs::remove_file(kit.mongod_pid_path());
        }
        result
    }

    fn ensure_backend(
        kit: &LocalKit,
        steps: &mut Vec<String>,
    ) -> Result<(Option<u32>, bool), LocalError> {
        if backend_is_healthy() {
            steps.push(format!(
                "Reload Backend már fut és válaszol (127.0.0.1:{LOCAL_BACKEND_PORT})."
            ));
            return Ok((
                tracked_process(&kit.backend_pid_path(), BACKEND_NAMES),
                false,
            ));
        }
        if tcp_port_open(LOCAL_BACKEND_PORT) {
            return Err(LocalError::BackendUnresponsive {
                port: LOCAL_BACKEND_PORT,
            });
        }
        if tcp_port_open(LOCAL_XMPP_PORT) {
            return Err(LocalError::PortInUse {
                port: LOCAL_XMPP_PORT,
            });
        }

        create_dir(&kit.logs_dir(), "Reload Backend")?;
        create_dir(&kit.run_dir(), "Reload Backend")?;

        let out_path = kit.backend_out_log_path();
        let err_path = kit.backend_err_log_path();
        let out_file = fs::File::create(&out_path).map_err(|error| LocalError::SpawnFailed {
            service: "Reload Backend",
            message: format!(
                "nem sikerült megnyitni a naplófájlt ({}): {error}",
                out_path.display()
            ),
        })?;
        let err_file = fs::File::create(&err_path).map_err(|error| LocalError::SpawnFailed {
            service: "Reload Backend",
            message: format!(
                "nem sikerült megnyitni a naplófájlt ({}): {error}",
                err_path.display()
            ),
        })?;

        let stdin = open_null_input().map_err(|error| LocalError::SpawnFailed {
            service: "Reload Backend",
            message: format!("nem sikerült a NUL megnyitása: {error}"),
        })?;
        let process = spawn_service(
            &kit.node_exe(),
            &[OsString::from("index.js")],
            &kit.reload_dir(),
            stdin,
            out_file,
            err_file,
        )
        .map_err(|error| LocalError::SpawnFailed {
            service: "Reload Backend",
            message: error.to_string(),
        })?;
        let pid = process.id();
        if let Err(error) = write_pid_file(&kit.backend_pid_path(), pid) {
            process.terminate();
            return Err(LocalError::SpawnFailed {
                service: "Reload Backend",
                message: format!("nem sikerült a PID-fájl írása: {error}"),
            });
        }

        let deadline = Instant::now() + BACKEND_START_TIMEOUT;
        let result = loop {
            if backend_is_healthy() && tcp_port_open(LOCAL_XMPP_PORT) {
                steps.push(format!(
                    "Reload Backend elindult (PID {pid}, HTTP 127.0.0.1:{LOCAL_BACKEND_PORT}, XMPP/matchmaker {LOCAL_XMPP_PORT})."
                ));
                break Ok((Some(pid), true));
            }
            if let Some(code) = process.exited() {
                break Err(backend_start_failed(
                    format!("a folyamat kilépett (kilépési kód: {code})"),
                    &out_path,
                    &err_path,
                ));
            }
            if Instant::now() >= deadline {
                process.terminate();
                break Err(backend_start_failed(
                    format!(
                        "{} másodpercen belül nem lett egészséges (HTTP /unknown)",
                        BACKEND_START_TIMEOUT.as_secs()
                    ),
                    &out_path,
                    &err_path,
                ));
            }
            std::thread::sleep(SERVICE_POLL_INTERVAL);
        };
        if result.is_err() {
            let _ = fs::remove_file(kit.backend_pid_path());
        }
        result
    }

    fn create_dir(path: &Path, service: &'static str) -> Result<(), LocalError> {
        fs::create_dir_all(path).map_err(|error| LocalError::SpawnFailed {
            service,
            message: format!(
                "nem sikerült létrehozni a mappát ({}): {error}",
                path.display()
            ),
        })
    }

    fn start_failed(service: &'static str, reason: String, log_path: &Path) -> LocalError {
        LocalError::StartFailed {
            service,
            reason,
            log_path: log_path.to_path_buf(),
            log_tail: tail_lines(log_path, LOG_TAIL_LINES),
        }
    }

    fn backend_start_failed(reason: String, out_path: &Path, err_path: &Path) -> LocalError {
        let err_tail = tail_lines(err_path, LOG_TAIL_LINES);
        if !err_tail.trim().is_empty() {
            LocalError::StartFailed {
                service: "Reload Backend",
                reason,
                log_path: err_path.to_path_buf(),
                log_tail: err_tail,
            }
        } else {
            LocalError::StartFailed {
                service: "Reload Backend",
                reason,
                log_path: out_path.to_path_buf(),
                log_tail: tail_lines(out_path, LOG_TAIL_LINES),
            }
        }
    }

    fn stop_tracked(
        pid_file: &Path,
        expected_names: &[&str],
        label: &str,
        steps: &mut Vec<String>,
    ) -> Result<(), LocalError> {
        if let Some(pid) = tracked_process(pid_file, expected_names) {
            kill_tree(pid)?;
            wait_until_exited(pid, Duration::from_secs(5));
            steps.push(format!("{label} leállítva (PID {pid})."));
        } else {
            steps.push(format!(
                "{label} nem a készletből fut (nincs élő PID-fájl)."
            ));
        }
        let _ = fs::remove_file(pid_file);
        Ok(())
    }

    fn kill_tree(pid: u32) -> Result<(), LocalError> {
        let taskkill = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
            .join("System32")
            .join("taskkill.exe");
        let status = Command::new(taskkill)
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|error| LocalError::StopFailed {
                message: format!("taskkill nem indítható: {error}"),
            })?;
        if status.success() || process_image_name(pid).is_none() {
            return Ok(());
        }
        Err(LocalError::StopFailed {
            message: format!("taskkill /PID {pid} /T /F hiba ({status})"),
        })
    }

    fn wait_until_exited(pid: u32, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline && process_image_name(pid).is_some() {
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn wait_port_closed(port: u16, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        loop {
            if !tcp_port_open(port) {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(SERVICE_POLL_INTERVAL);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn system32_exe(name: &str) -> PathBuf {
            std::env::var_os("SystemRoot")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
                .join("System32")
                .join(name)
        }

        #[test]
        fn command_line_quotes_arguments_like_windows_does() {
            let line = build_command_line(
                Path::new(r"C:\Program Files\Starless\node.exe"),
                &[
                    OsString::from("index.js"),
                    OsString::from("hello world"),
                    OsString::from(r#"say "hi""#),
                    OsString::from(r"C:\trailing dir\"),
                    OsString::from(r"ékezet és szóköz"),
                    OsString::from(""),
                ],
            );
            let text = String::from_utf16(&line[..line.len() - 1]).expect("utf16");
            assert_eq!(
                text,
                r#""C:\Program Files\Starless\node.exe" index.js "hello world" "say \"hi\"" "C:\trailing dir\\" "ékezet és szóköz" """#
            );
        }

        #[test]
        fn spawn_service_redirects_stdout_stderr_and_reports_exit_code() {
            let dir = tempfile::tempdir().expect("temp dir");
            let out_path = dir.path().join("out.log");
            let err_path = dir.path().join("err.log");
            let out_file = File::create(&out_path).expect("create out log");
            let err_file = File::create(&err_path).expect("create err log");
            let stdin = open_null_input().expect("open NUL input");

            let process = spawn_service(
                &system32_exe("cmd.exe"),
                &[
                    OsString::from("/d"),
                    OsString::from("/c"),
                    OsString::from("echo hello-from-spawn& echo oops-from-spawn 1>&2"),
                ],
                dir.path(),
                stdin,
                out_file,
                err_file,
            )
            .expect("spawn cmd");

            let deadline = Instant::now() + Duration::from_secs(30);
            let code = loop {
                if let Some(code) = process.exited() {
                    break code;
                }
                assert!(Instant::now() < deadline, "cmd /c did not exit");
                std::thread::sleep(Duration::from_millis(50));
            };
            assert_eq!(code, 0);
            let stdout = fs::read_to_string(&out_path).expect("read stdout log");
            let stderr = fs::read_to_string(&err_path).expect("read stderr log");
            assert!(stdout.contains("hello-from-spawn"), "stdout: {stdout:?}");
            assert!(stderr.contains("oops-from-spawn"), "stderr: {stderr:?}");
            assert!(!stdout.contains("oops-from-spawn"), "stdout: {stdout:?}");
        }

        #[test]
        fn service_process_can_be_terminated_while_running() {
            let dir = tempfile::tempdir().expect("temp dir");
            let process = spawn_service(
                &system32_exe("ping.exe"),
                &[
                    OsString::from("-n"),
                    OsString::from("30"),
                    OsString::from("127.0.0.1"),
                ],
                dir.path(),
                open_null_input().expect("open NUL input"),
                open_null_output().expect("open NUL output"),
                open_null_output().expect("open NUL error"),
            )
            .expect("spawn ping");

            assert_eq!(process.exited(), None, "ping exited immediately");
            process.terminate();
            assert!(
                process.exited().is_some(),
                "ping still running after terminate"
            );
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    pub(super) fn start_local_backend(_kit: &LocalKit) -> Result<LocalStartReport, LocalError> {
        Err(LocalError::UnsupportedPlatform)
    }

    pub(super) fn stop_local_backend(_kit: &LocalKit) -> Result<LocalStopReport, LocalError> {
        Err(LocalError::UnsupportedPlatform)
    }

    pub(super) fn process_image_name(_pid: u32) -> Option<String> {
        None
    }
}

fn process_image_name(pid: u32) -> Option<String> {
    platform::process_image_name(pid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    fn touch(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(path, b"fake").expect("write file");
    }

    fn fake_kit(root: &Path) {
        let kit = LocalKit::new(root);
        touch(&kit.mongod_exe());
        touch(&kit.node_exe());
        touch(&kit.reload_dir().join("index.js"));
        for name in KIT_DLLS {
            touch(&kit.dist_dir().join(name));
        }
    }

    fn fake_profile(executable: PathBuf) -> Profile {
        Profile {
            id: "test".to_string(),
            name: "Teszt profil".to_string(),
            path: executable
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_default(),
            executable: Some(executable),
            extra_args: String::new(),
            build_id: Some("13.40".to_string()),
            is_target: true,
        }
    }

    #[test]
    fn kit_layout_matches_the_powershell_kit() {
        let kit = LocalKit::new(r"C:\workspace\starless-b1");
        assert_eq!(
            kit.mongod_exe(),
            PathBuf::from(r"C:\workspace\starless-b1\components\mongodb\bin\mongod.exe")
        );
        assert_eq!(
            kit.node_exe(),
            PathBuf::from(r"C:\workspace\starless-b1\components\node22\node.exe")
        );
        assert_eq!(
            kit.reload_dir(),
            PathBuf::from(r"C:\workspace\starless-b1\components\reload-backend")
        );
        assert_eq!(
            kit.mongod_pid_path(),
            PathBuf::from(r"C:\workspace\starless-b1\run\mongod.pid")
        );
        assert_eq!(
            kit.backend_pid_path(),
            PathBuf::from(r"C:\workspace\starless-b1\run\backend.pid")
        );
        assert_eq!(
            kit.mongod_log_path(),
            PathBuf::from(r"C:\workspace\starless-b1\logs\mongod.log")
        );
        assert_eq!(
            kit.data_dir(),
            PathBuf::from(r"C:\workspace\starless-b1\data\mongodb")
        );
    }

    #[test]
    fn missing_components_are_listed_and_client_is_optional() {
        let dir = tempfile::tempdir().expect("temp dir");
        let kit = LocalKit::new(dir.path());

        let missing = kit.missing_components(false);
        assert_eq!(missing.len(), 5, "missing: {missing:?}");
        assert!(missing.iter().any(|item| item.starts_with("MongoDB")));
        assert!(missing.iter().any(|item| item.starts_with("Node.js 22")));
        assert!(missing
            .iter()
            .any(|item| item.starts_with("Reload Backend")));
        assert!(missing
            .iter()
            .any(|item| item == "Tellurium.dll (dist\\Tellurium.dll)"));
        assert!(missing
            .iter()
            .any(|item| item == "Erbium.dll (dist\\Erbium.dll)"));
        assert!(!missing.iter().any(|item| item.contains(KIT_CLIENT_DLL)));

        fake_kit(dir.path());
        assert!(kit.missing_components(false).is_empty());
        assert!(kit.is_ready(false));
        assert!(kit.is_backend_ready());

        let missing = kit.missing_components(true);
        assert_eq!(
            missing,
            vec![format!("{KIT_CLIENT_DLL} (dist\\{KIT_CLIENT_DLL})")]
        );
        assert!(!kit.is_ready(true));

        touch(&kit.dist_dir().join(KIT_CLIENT_DLL));
        assert!(kit.is_ready(true));
    }

    #[test]
    fn ensure_kit_ready_reports_missing_folder_and_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        let missing_root = dir.path().join("nincs-ilyen-keszlet");
        assert_eq!(
            ensure_kit_ready(&LocalKit::new(&missing_root), false),
            Err(LocalError::KitNotFound(missing_root))
        );

        let empty = dir.path().join("empty-kit");
        fs::create_dir_all(&empty).expect("create empty kit");
        let error = ensure_kit_ready(&LocalKit::new(&empty), false).unwrap_err();
        assert!(matches!(error, LocalError::MissingComponents(_)));
        assert!(error.to_string().contains("b1.cmd setup"));

        let full = dir.path().join("full-kit");
        fake_kit(&full);
        assert_eq!(ensure_kit_ready(&LocalKit::new(&full), false), Ok(()));
        assert!(ensure_kit_ready(&LocalKit::new(&full), true).is_err());
    }

    #[test]
    fn detects_kit_like_folders() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert!(!looks_like_kit(dir.path()));
        let kit = dir.path().join("starless-b1");
        fs::create_dir_all(kit.join("dist")).expect("create dist");
        assert!(looks_like_kit(&kit));
        assert!(!looks_like_kit(&dir.path().join("missing")));
    }

    #[test]
    fn status_reports_stopped_kit_and_missing_path() {
        let dir = tempfile::tempdir().expect("temp dir");
        let missing = dir.path().join("no-kit");
        let status = local_status(Some(&missing), false);
        assert!(!status.kit_exists);
        assert!(!status.ready);
        assert!(!status.backend_ready);
        assert!(!status.missing.is_empty());
        assert_eq!(status.mongod_pid, None);
        assert_eq!(status.backend_pid, None);

        let none = local_status(None, false);
        assert_eq!(none.kit_path, None);
        assert!(!none.kit_exists);
        assert!(!none.backend_ready);
        assert!(none.missing.is_empty());

        let full = dir.path().join("full-kit");
        fake_kit(&full);
        let status = local_status(Some(&full), false);
        assert!(status.kit_exists);
        assert!(status.ready);
        assert!(status.backend_ready);
        assert!(status.missing.is_empty());

        // Removing one DLL keeps the backend startable but not launch-ready.
        fs::remove_file(full.join("dist").join("Erbium.dll")).expect("remove DLL");
        let status = local_status(Some(&full), false);
        assert!(status.kit_exists);
        assert!(!status.ready);
        assert!(status.backend_ready);
        assert_eq!(status.missing.len(), 1);
    }

    #[test]
    fn pid_files_are_parsed_strictly() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("run").join("test.pid");

        assert_eq!(read_pid_file(&path), None);
        write_pid_file(&path, 4321).expect("write pid");
        assert_eq!(read_pid_file(&path), Some(4321));

        fs::write(&path, "  987\n").expect("write padded pid");
        assert_eq!(read_pid_file(&path), Some(987));

        for invalid in ["", "abc", "0", "-5", "12 34"] {
            fs::write(&path, invalid).expect("write invalid pid");
            assert_eq!(read_pid_file(&path), None, "input: {invalid:?}");
        }
    }

    #[test]
    fn tail_lines_returns_only_the_requested_lines() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("log.txt");
        assert_eq!(tail_lines(&path, 3), "");

        fs::write(&path, "sor1\nsor2\nsor3\nsor4\nsor5\n").expect("write log");
        assert_eq!(tail_lines(&path, 2), "sor4\nsor5");
        assert_eq!(tail_lines(&path, 10), "sor1\nsor2\nsor3\nsor4\nsor5");
        assert_eq!(tail_lines(&path, 0), "");
    }

    #[test]
    fn tcp_probe_detects_a_listening_port() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let port = listener.local_addr().expect("addr").port();
        assert!(tcp_port_open(port));

        drop(listener);
        assert!(!tcp_port_open(port));
    }

    #[test]
    fn http_health_check_requires_status_200() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let address = listener.local_addr().expect("addr");
        let server = thread::spawn(move || {
            let responses = [
                "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok",
                "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n",
            ];
            for response in responses {
                let (mut stream, _) = listener.accept().expect("accept");
                let mut request = [0u8; 256];
                let read = stream.read(&mut request).expect("read request");
                let text = String::from_utf8_lossy(&request[..read]);
                assert!(text.starts_with("GET /unknown HTTP/1.1\r\n"));
                stream
                    .write_all(response.as_bytes())
                    .expect("write response");
            }
        });

        assert!(http_ok(address, LOCAL_HEALTH_PATH));
        assert!(!http_ok(address, LOCAL_HEALTH_PATH));
        server.join().expect("server thread");
    }

    #[test]
    fn http_health_check_fails_on_closed_port() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let address = listener.local_addr().expect("addr");
        drop(listener);
        assert!(!http_ok(address, LOCAL_HEALTH_PATH));
    }

    #[test]
    fn start_and_stop_validate_the_kit_before_platform_support() {
        let dir = tempfile::tempdir().expect("temp dir");
        let missing = dir.path().join("no-kit");
        assert_eq!(
            start_local_backend(&LocalKit::new(&missing)),
            Err(LocalError::KitNotFound(missing.clone()))
        );
        assert_eq!(
            stop_local_backend(&LocalKit::new(&missing)),
            Err(LocalError::KitNotFound(missing))
        );

        let empty = dir.path().join("empty-kit");
        fs::create_dir_all(&empty).expect("create empty kit");
        let error = start_local_backend(&LocalKit::new(&empty)).unwrap_err();
        assert!(matches!(error, LocalError::MissingComponents(_)));

        #[cfg(not(windows))]
        {
            let full = dir.path().join("full-kit");
            fake_kit(&full);
            assert_eq!(
                start_local_backend(&LocalKit::new(&full)),
                Err(LocalError::UnsupportedPlatform)
            );
            assert_eq!(
                stop_local_backend(&LocalKit::new(&full)),
                Err(LocalError::UnsupportedPlatform)
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn process_image_name_matches_the_current_test_process() {
        let exe = std::env::current_exe().expect("current exe");
        let expected = exe.file_name().expect("exe name").to_string_lossy();
        let found = process_image_name(std::process::id()).expect("image name");
        assert!(
            found.eq_ignore_ascii_case(&expected),
            "{found} != {expected}"
        );
        assert_eq!(process_image_name(u32::MAX), None);
    }

    #[test]
    fn launch_with_kit_validates_dlls_before_spawning_the_game() {
        let dir = tempfile::tempdir().expect("temp dir");
        let fake_exe = dir.path().join("game").join(GAME_EXECUTABLE_NAME);
        touch(&fake_exe);
        let profile = fake_profile(fake_exe);

        let kit_root = dir.path().join("kit");
        fs::create_dir_all(kit_root.join("dist")).expect("create dist");
        let kit = LocalKit::new(&kit_root);

        // Nothing in dist\, so the very first DLL is reported and the game is
        // never spawned (on any platform).
        let error = launch_profile_with_kit(&profile, &kit, false, Duration::ZERO)
            .err()
            .expect("missing DLL must fail");
        assert!(error.contains("Tellurium.dll"), "{error}");

        touch(&kit_root.join("dist").join("Tellurium.dll"));
        touch(&kit_root.join("dist").join("Erbium.dll"));
        let error = launch_profile_with_kit(&profile, &kit, true, Duration::ZERO)
            .err()
            .expect("missing optional DLL must fail");
        assert!(error.contains("ErbiumClient.dll"), "{error}");
    }

    #[test]
    fn local_settings_defaults_and_camel_case_json() {
        let settings = LocalSettings::default();
        assert!(!settings.enabled);
        assert!(!settings.with_client);
        assert_eq!(settings.kit_path, None);

        let json = serde_json::to_string(&settings).expect("serialize");
        assert!(json.contains("\"kitPath\":null"), "{json}");
        assert!(json.contains("\"withClient\":false"), "{json}");

        // Older settings without a `local` object still parse.
        let parsed: LocalSettings = serde_json::from_str("{\"enabled\":true}").expect("parse");
        assert!(parsed.enabled);
        assert_eq!(parsed.kit_path, None);
    }
}
