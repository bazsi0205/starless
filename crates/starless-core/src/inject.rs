//! DLL injection into a running game process (B section, "Starless Local").
//!
//! On Windows a DLL is loaded with the classic remote-thread technique:
//! the DLL path is written into the target process, a remote thread calls
//! `LoadLibraryW` with that path and the thread's exit code tells whether the
//! module was loaded. Both Erbium and Tellurium are regular DLLs whose
//! `DllMain` starts their own worker thread, so no manual mapping is needed.
//!
//! Everywhere else the module still compiles and only reports
//! [`InjectError::UnsupportedPlatform`] after validating the input paths.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// Kit DLLs loaded by default, in injection order: redirect first, then the
/// gameserver, so the HTTP hooks are already active before anything talks to
/// the backend.
pub const KIT_DLLS: &[&str] = &["Tellurium.dll", "Erbium.dll"];

/// Optional client-side tweak DLL (F3/F4 edit helpers); never loaded by
/// default.
pub const KIT_CLIENT_DLL: &str = "ErbiumClient.dll";

/// How long to wait for the remote `LoadLibraryW` call to return.
pub const REMOTE_LOAD_TIMEOUT: Duration = Duration::from_secs(15);

/// Poll interval while waiting for the game process to appear.
pub const PROCESS_POLL_INTERVAL: Duration = Duration::from_millis(250);

/// A running process found by executable name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    /// Process identifier.
    pub pid: u32,
    /// Executable file name, e.g. `FortniteClient-Win64-Shipping.exe`.
    pub name: String,
}

/// Successful injection of one DLL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InjectionReport {
    /// Target process identifier.
    pub pid: u32,
    /// Absolute path of the injected DLL.
    pub dll: PathBuf,
}

/// Errors produced while locating a process or injecting a DLL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectError {
    /// DLL injection is only implemented on Windows.
    UnsupportedPlatform,
    /// No DLL path was given.
    EmptyDllPath,
    /// The DLL file does not exist.
    DllNotFound(PathBuf),
    /// The given DLL path exists but is not a file.
    DllNotAFile(PathBuf),
    /// No running process matches the given name.
    NoProcess(String),
    /// More than one running process matches the given name.
    MultipleProcesses {
        /// Executable name that was searched for.
        name: String,
        /// PIDs of the matching processes, sorted ascending.
        pids: Vec<u32>,
    },
    /// `OpenProcess` failed (missing process, access denied, ...).
    OpenProcess {
        /// Target process identifier.
        pid: u32,
        /// Win32 error code.
        code: u32,
    },
    /// A Win32 API step failed while injecting a DLL.
    Windows {
        /// DLL being injected, when the step is tied to one.
        dll: Option<PathBuf>,
        /// Name of the API step that failed.
        step: &'static str,
        /// Win32 error code.
        code: u32,
    },
    /// The remote `LoadLibraryW` call did not return in time.
    Timeout {
        /// DLL being injected.
        dll: PathBuf,
        /// Timeout in seconds.
        seconds: u64,
    },
    /// `LoadLibraryW` ran in the target process but returned `NULL`.
    LoadLibraryFailed {
        /// Target process identifier.
        pid: u32,
        /// DLL that could not be loaded.
        dll: PathBuf,
    },
}

impl fmt::Display for InjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InjectError::UnsupportedPlatform => {
                write!(f, "A DLL-injektálás csak Windows alatt működik.")
            }
            InjectError::EmptyDllPath => {
                write!(f, "Nem adtál meg DLL-t a betöltéshez.")
            }
            InjectError::DllNotFound(path) => {
                write!(f, "A DLL nem található: {}", path.display())
            }
            InjectError::DllNotAFile(path) => {
                write!(f, "A megadott DLL-útvonal nem fájl: {}", path.display())
            }
            InjectError::NoProcess(name) => write!(
                f,
                "Nem található futó folyamat ezzel a névvel: {name}. Indítsd el előbb a játékot, vagy használd a --wait opciót."
            ),
            InjectError::MultipleProcesses { name, pids } => {
                let list = pids
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(
                    f,
                    "Több folyamat is fut ezzel a névvel: {name} (PID: {list}). Add meg a --pid opcióval, melyikbe injektáljunk."
                )
            }
            InjectError::OpenProcess { pid, code } => write!(
                f,
                "Nem sikerült megnyitni a(z) {pid} PID-ű folyamatot (hibakód: {code}). Lehet, hogy közben kilépett, vagy nincs jogosultság (próbáld rendszergazdaként)."
            ),
            InjectError::Windows { dll, step, code } => match dll {
                Some(dll) => write!(
                    f,
                    "Windows API hiba a(z) {} betöltése közben ({step}, hibakód: {code}).",
                    dll.display()
                ),
                None => write!(
                    f,
                    "Windows API hiba ({step}, hibakód: {code})."
                ),
            },
            InjectError::Timeout { dll, seconds } => write!(
                f,
                "A(z) {} betöltése {seconds} másodpercen belül nem fejeződött be (a DllMain lefagyott?).",
                dll.display()
            ),
            InjectError::LoadLibraryFailed { pid, dll } => write!(
                f,
                "A(z) {} betöltése a(z) {pid} PID-ű folyamatban NULL-t adott vissza. Ok lehet: nem 64 bites a DLL vagy a folyamat, hiányzó függőség, vagy a DllMain false-t adott.",
                dll.display()
            ),
        }
    }
}

impl std::error::Error for InjectError {}

/// Returns the default DLL list of a Starless B1 kit directory, in injection
/// order. `with_client` appends the optional `ErbiumClient.dll`.
pub fn kit_dll_paths(kit_dir: &Path, with_client: bool) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = KIT_DLLS.iter().map(|name| kit_dir.join(name)).collect();
    if with_client {
        paths.push(kit_dir.join(KIT_CLIENT_DLL));
    }
    paths
}

/// Checks that `path` names an existing file and returns its absolute path.
pub fn resolve_dll_path(path: &Path) -> Result<PathBuf, InjectError> {
    if path.as_os_str().is_empty() {
        return Err(InjectError::EmptyDllPath);
    }
    if !path.exists() {
        return Err(InjectError::DllNotFound(path.to_path_buf()));
    }
    if !path.is_file() {
        return Err(InjectError::DllNotAFile(path.to_path_buf()));
    }
    Ok(std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()))
}

/// Lists running processes whose executable name matches `name`
/// (case-insensitive; any folder prefix in `name` is ignored).
pub fn find_processes_by_name(name: &str) -> Result<Vec<ProcessInfo>, InjectError> {
    platform_find_processes(name)
}

#[cfg(windows)]
fn platform_find_processes(name: &str) -> Result<Vec<ProcessInfo>, InjectError> {
    windows::find_processes_by_name(name)
}

#[cfg(not(windows))]
fn platform_find_processes(name: &str) -> Result<Vec<ProcessInfo>, InjectError> {
    let _ = name;
    Err(InjectError::UnsupportedPlatform)
}

/// Resolves the injection target: an explicit `pid` wins; otherwise the
/// single process called `name` is used, polling for up to `wait` until it
/// appears.
pub fn resolve_inject_target(
    pid: Option<u32>,
    name: &str,
    wait: Duration,
) -> Result<u32, InjectError> {
    if let Some(pid) = pid {
        return Ok(pid);
    }

    let deadline = Instant::now() + wait;
    loop {
        let found = find_processes_by_name(name)?;
        match found.len() {
            0 => {}
            1 => return Ok(found[0].pid),
            _ => {
                let pids = found.iter().map(|process| process.pid).collect();
                return Err(InjectError::MultipleProcesses {
                    name: name.to_string(),
                    pids,
                });
            }
        }

        if Instant::now() >= deadline {
            return Err(InjectError::NoProcess(name.to_string()));
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
}

/// Injects one DLL into the process `pid` with a remote `LoadLibraryW` call.
pub fn inject_dll(pid: u32, dll_path: &Path) -> Result<InjectionReport, InjectError> {
    let resolved = resolve_dll_path(dll_path)?;
    inject_resolved(pid, &resolved)?;
    Ok(InjectionReport { pid, dll: resolved })
}

#[cfg(windows)]
fn inject_resolved(pid: u32, resolved: &Path) -> Result<(), InjectError> {
    windows::inject_dll(pid, resolved)
}

#[cfg(not(windows))]
fn inject_resolved(pid: u32, resolved: &Path) -> Result<(), InjectError> {
    let _ = (pid, resolved);
    Err(InjectError::UnsupportedPlatform)
}

/// Injects several DLLs into `pid`, in order, stopping at the first error.
///
/// All paths are validated before the first DLL is loaded, so a typo in the
/// list does not leave the game half-injected.
pub fn inject_dlls(pid: u32, dlls: &[PathBuf]) -> Result<Vec<InjectionReport>, InjectError> {
    if dlls.is_empty() {
        return Err(InjectError::EmptyDllPath);
    }
    let mut resolved = Vec::with_capacity(dlls.len());
    for dll in dlls {
        resolved.push(resolve_dll_path(dll)?);
    }
    let mut reports = Vec::with_capacity(resolved.len());
    for dll in resolved {
        reports.push(inject_dll(pid, &dll)?);
    }
    Ok(reports)
}

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
    };
    use windows_sys::Win32::System::Diagnostics::Debug::WriteProcessMemory;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows_sys::Win32::System::Memory::{
        VirtualAllocEx, VirtualFreeEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE,
    };
    use windows_sys::Win32::System::Threading::{
        CreateRemoteThread, GetExitCodeThread, OpenProcess, WaitForSingleObject,
        LPTHREAD_START_ROUTINE, PROCESS_CREATE_THREAD, PROCESS_QUERY_INFORMATION,
        PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
    };

    use super::{InjectError, ProcessInfo, REMOTE_LOAD_TIMEOUT};

    /// Closes a Win32 handle on drop.
    struct OwnedHandle(HANDLE);

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                // SAFETY: the handle came from a successful Win32 call and is
                // owned exclusively by this guard.
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }

    /// Frees memory allocated in the target process on drop.
    struct RemoteAllocation {
        process: HANDLE,
        pointer: *mut c_void,
    }

    impl Drop for RemoteAllocation {
        fn drop(&mut self) {
            // SAFETY: `pointer` came from `VirtualAllocEx` on `process` and is
            // released exactly once.
            unsafe {
                VirtualFreeEx(self.process, self.pointer, 0, MEM_RELEASE);
            }
        }
    }

    pub(super) fn find_processes_by_name(name: &str) -> Result<Vec<ProcessInfo>, InjectError> {
        let wanted = name.trim().rsplit(['\\', '/']).next().unwrap_or("").trim();
        if wanted.is_empty() {
            return Ok(Vec::new());
        }

        // SAFETY: no pointers are passed; the returned handle is checked and
        // wrapped in `OwnedHandle`.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot.is_null() || snapshot == INVALID_HANDLE_VALUE {
            // SAFETY: plain accessor of the calling thread's last error.
            let code = unsafe { GetLastError() };
            return Err(InjectError::Windows {
                dll: None,
                step: "CreateToolhelp32Snapshot",
                code,
            });
        }
        let snapshot = OwnedHandle(snapshot);

        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = Vec::new();
        // SAFETY: `snapshot` is a valid snapshot handle and `entry` is a
        // properly sized, writable PROCESSENTRY32W.
        let mut has_entry = unsafe { Process32FirstW(snapshot.0, &mut entry) } != 0;
        while has_entry {
            let end = entry
                .szExeFile
                .iter()
                .position(|&unit| unit == 0)
                .unwrap_or(entry.szExeFile.len());
            let exe_name = String::from_utf16_lossy(&entry.szExeFile[..end]);
            if exe_name.eq_ignore_ascii_case(wanted) {
                found.push(ProcessInfo {
                    pid: entry.th32ProcessID,
                    name: exe_name,
                });
            }
            // SAFETY: same live snapshot and entry buffer as above.
            has_entry = unsafe { Process32NextW(snapshot.0, &mut entry) } != 0;
        }

        found.sort_by_key(|process| process.pid);
        Ok(found)
    }

    pub(super) fn inject_dll(pid: u32, dll_path: &Path) -> Result<(), InjectError> {
        let wide: Vec<u16> = dll_path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let wide_bytes = wide.len() * std::mem::size_of::<u16>();

        let access = PROCESS_CREATE_THREAD
            | PROCESS_QUERY_INFORMATION
            | PROCESS_VM_OPERATION
            | PROCESS_VM_WRITE
            | PROCESS_VM_READ;
        // SAFETY: plain Win32 call; the returned handle is checked and owned.
        let process = unsafe { OpenProcess(access, 0, pid) };
        if process.is_null() {
            // SAFETY: plain accessor of the calling thread's last error.
            let code = unsafe { GetLastError() };
            return Err(InjectError::OpenProcess { pid, code });
        }
        let process = OwnedHandle(process);

        let step_error = |step: &'static str| {
            // SAFETY: plain accessor of the calling thread's last error.
            let code = unsafe { GetLastError() };
            InjectError::Windows {
                dll: Some(dll_path.to_path_buf()),
                step,
                code,
            }
        };

        // kernel32.dll is mapped at the same address in every process of the
        // session, so the local LoadLibraryW address is valid in the target.
        let kernel32_name: Vec<u16> = "kernel32.dll"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        // SAFETY: valid NUL-terminated UTF-16 string; kernel32 is always loaded.
        let kernel32 = unsafe { GetModuleHandleW(kernel32_name.as_ptr()) };
        if kernel32.is_null() {
            return Err(step_error("GetModuleHandleW"));
        }
        // SAFETY: `kernel32` is a valid module handle and the name is a valid
        // NUL-terminated C string.
        let load_library = unsafe { GetProcAddress(kernel32, c"LoadLibraryW".as_ptr().cast()) };
        let Some(load_library) = load_library else {
            return Err(step_error("GetProcAddress(LoadLibraryW)"));
        };
        // SAFETY: `LoadLibraryW` has the `LPTHREAD_START_ROUTINE` ABI for the
        // single pointer argument it receives (a `PCWSTR`).
        let start: LPTHREAD_START_ROUTINE = Some(unsafe {
            std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                unsafe extern "system" fn(*mut c_void) -> u32,
            >(load_library)
        });

        // SAFETY: valid process handle; null requests a system-chosen address.
        let remote = unsafe {
            VirtualAllocEx(
                process.0,
                null(),
                wide_bytes,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_READWRITE,
            )
        };
        if remote.is_null() {
            return Err(step_error("VirtualAllocEx"));
        }
        let remote = RemoteAllocation {
            process: process.0,
            pointer: remote,
        };

        let mut written: usize = 0;
        // SAFETY: `remote.pointer` is a writable buffer of `wide_bytes` bytes
        // in the target process and `wide` has exactly that size.
        let write_ok = unsafe {
            WriteProcessMemory(
                process.0,
                remote.pointer.cast_const(),
                wide.as_ptr().cast(),
                wide_bytes,
                &mut written,
            )
        };
        if write_ok == 0 || written != wide_bytes {
            return Err(step_error("WriteProcessMemory"));
        }

        // SAFETY: `start` points to LoadLibraryW, the argument is the remote
        // UTF-16 path and the thread handle is checked below.
        let thread = unsafe {
            CreateRemoteThread(
                process.0,
                null(),
                0,
                start,
                remote.pointer.cast_const(),
                0,
                null_mut(),
            )
        };
        if thread.is_null() {
            return Err(step_error("CreateRemoteThread"));
        }
        let thread = OwnedHandle(thread);

        let timeout_ms = u32::try_from(REMOTE_LOAD_TIMEOUT.as_millis()).unwrap_or(u32::MAX);
        // SAFETY: `thread` is a valid thread handle.
        let wait = unsafe { WaitForSingleObject(thread.0, timeout_ms) };
        match wait {
            WAIT_OBJECT_0 => {}
            WAIT_TIMEOUT => {
                return Err(InjectError::Timeout {
                    dll: dll_path.to_path_buf(),
                    seconds: REMOTE_LOAD_TIMEOUT.as_secs(),
                });
            }
            code => {
                return Err(InjectError::Windows {
                    dll: Some(dll_path.to_path_buf()),
                    step: "WaitForSingleObject",
                    code,
                });
            }
        }

        let mut exit_code: u32 = 0;
        // SAFETY: `thread` is a valid handle and `exit_code` is writable.
        if unsafe { GetExitCodeThread(thread.0, &mut exit_code) } == 0 {
            return Err(step_error("GetExitCodeThread"));
        }
        if exit_code == 0 {
            return Err(InjectError::LoadLibraryFailed {
                pid,
                dll: dll_path.to_path_buf(),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn kit_dll_paths_keep_injection_order() {
        let dir = Path::new(r"C:\starless-b1\dist");
        assert_eq!(
            kit_dll_paths(dir, false),
            vec![dir.join("Tellurium.dll"), dir.join("Erbium.dll")]
        );
        assert_eq!(
            kit_dll_paths(dir, true),
            vec![
                dir.join("Tellurium.dll"),
                dir.join("Erbium.dll"),
                dir.join("ErbiumClient.dll")
            ]
        );
    }

    #[test]
    fn resolve_dll_path_validates_existence_and_kind() {
        let dir = tempfile::tempdir().expect("temp dir");
        let dll = dir.path().join("payload.dll");
        fs::write(&dll, b"fake").expect("write dll");

        assert_eq!(
            resolve_dll_path(Path::new("")),
            Err(InjectError::EmptyDllPath)
        );
        assert_eq!(
            resolve_dll_path(&dir.path().join("missing.dll")),
            Err(InjectError::DllNotFound(dir.path().join("missing.dll")))
        );
        assert_eq!(
            resolve_dll_path(dir.path()),
            Err(InjectError::DllNotAFile(dir.path().to_path_buf()))
        );
        let resolved = resolve_dll_path(&dll).expect("valid dll");
        assert!(resolved.is_absolute());
        assert_eq!(resolved.file_name(), dll.file_name());
    }

    #[test]
    fn inject_dlls_validates_every_path_before_injecting() {
        let dir = tempfile::tempdir().expect("temp dir");
        let dll = dir.path().join("first.dll");
        fs::write(&dll, b"fake").expect("write dll");
        let missing = dir.path().join("second.dll");

        assert_eq!(inject_dlls(1, &[]), Err(InjectError::EmptyDllPath));
        // The second path is missing, so the error must point at it even on
        // Windows where the first DLL would otherwise be loaded.
        assert_eq!(
            inject_dlls(1, &[dll, missing.clone()]),
            Err(InjectError::DllNotFound(missing))
        );
    }

    #[test]
    fn explicit_pid_skips_process_lookup() {
        assert_eq!(
            resolve_inject_target(Some(4242), "Whatever.exe", Duration::ZERO),
            Ok(4242)
        );
    }

    #[test]
    fn missing_dll_is_reported_before_platform_support() {
        let dir = tempfile::tempdir().expect("temp dir");
        let missing = dir.path().join("nope.dll");
        assert_eq!(
            inject_dll(1, &missing),
            Err(InjectError::DllNotFound(missing))
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn windows_only_functions_report_unsupported_platform_elsewhere() {
        let dir = tempfile::tempdir().expect("temp dir");
        let dll = dir.path().join("payload.dll");
        fs::write(&dll, b"fake").expect("write dll");

        assert_eq!(inject_dll(1, &dll), Err(InjectError::UnsupportedPlatform));
        assert_eq!(
            find_processes_by_name("FortniteClient-Win64-Shipping.exe"),
            Err(InjectError::UnsupportedPlatform)
        );
        assert_eq!(
            resolve_inject_target(None, "anything", Duration::ZERO),
            Err(InjectError::UnsupportedPlatform)
        );
    }

    #[cfg(windows)]
    #[test]
    fn finds_the_current_test_process_by_name() {
        let exe = std::env::current_exe().expect("current exe");
        let name = exe
            .file_name()
            .and_then(|value| value.to_str())
            .expect("exe name");
        let pid = std::process::id();

        let found = find_processes_by_name(name).expect("process lookup");
        assert!(
            found.iter().any(|process| process.pid == pid),
            "own pid {pid} not found among {found:?}"
        );

        // A path prefix and different casing are accepted as well.
        let upper = name.to_uppercase();
        let with_prefix = format!(r"C:\some\folder\{upper}");
        let found = find_processes_by_name(&with_prefix).expect("process lookup");
        assert!(found.iter().any(|process| process.pid == pid));

        let target = resolve_inject_target(None, name, Duration::ZERO).expect("target");
        assert!(found.iter().any(|process| process.pid == target));
    }

    #[cfg(windows)]
    #[test]
    fn unknown_process_name_reports_no_process() {
        let name = format!("starless-definitely-missing-{}.exe", std::process::id());
        assert_eq!(
            resolve_inject_target(None, &name, Duration::ZERO),
            Err(InjectError::NoProcess(name))
        );
    }
}
