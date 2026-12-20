use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use clap::{Parser, Subcommand};
use starless_core::{
    detect_kit_dir, guess_build_id, inject_dll, is_target_build, kit_dll_paths, local_status,
    news_catalog, resolve_dll_path, resolve_inject_target, start_local_backend, stop_local_backend,
    target_build_info, LocalKit, GAME_EXECUTABLE_NAME, LOCAL_BACKEND_PORT, LOCAL_MONGODB_PORT,
    LOCAL_XMPP_PORT, TARGET_BUILD,
};

#[derive(Parser)]
#[command(name = "starless", version, about = "Starless parancssori eszközök")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Információk a célverzióról
    Target,
    /// Egy Fortnite build mappa vagy fájl alapján megpróbálja felismerni a verziót
    Scan {
        /// A build mappa vagy exe útvonala
        path: PathBuf,
    },
    /// Környezet-ellenőrzés
    Doctor,
    /// A legfrissebb hírek listázása a beépített katalógusból
    News {
        /// Nyelv: hu vagy en
        #[arg(long, default_value = "hu", value_parser = ["hu", "en"])]
        lang: String,
        /// Legfeljebb ennyi hír jelenjen meg
        #[arg(long, default_value_t = 5)]
        limit: usize,
    },
    /// DLL(ek) betöltése futó Fortnite-folyamatba (Windows; a B1 készlet DLL-jeihez)
    Inject {
        /// A célfolyamat neve
        #[arg(long, default_value = GAME_EXECUTABLE_NAME)]
        process: String,
        /// Konkrét folyamat-azonosító; ha meg van adva, a --process és a --wait nem számít
        #[arg(long)]
        pid: Option<u32>,
        /// Egy DLL, ebben a sorrendben (többször megadható)
        #[arg(long, value_name = "DLL", conflicts_with = "kit_dir")]
        dll: Vec<PathBuf>,
        /// Starless B1 készletmappa: Tellurium.dll, majd Erbium.dll innen
        #[arg(long, value_name = "MAPPA")]
        kit_dir: Option<PathBuf>,
        /// Az opcionális ErbiumClient.dll-t is betölti (csak --kit-dir mellett)
        #[arg(long, requires = "kit_dir")]
        with_client: bool,
        /// Ennyi másodpercig vár a folyamat megjelenésére
        #[arg(long, default_value_t = 0)]
        wait: u64,
        /// Injektálás előtti várakozás másodpercben (pl. a játék betöltődésére)
        #[arg(long, default_value_t = 0)]
        delay: u64,
    },
    /// A helyi B1 szerver-készlet kezelése (Windows): állapot, indítás, leállítás
    Local {
        #[command(subcommand)]
        action: LocalCommands,
    },
}

#[derive(Subcommand)]
enum LocalCommands {
    /// A B1 készlet és a helyi szolgáltatások állapota
    Status {
        /// B1 készletmappa (alapból: STARLESS_B1_ROOT vagy a repó melletti starless-b1)
        #[arg(long, value_name = "MAPPA")]
        kit_dir: Option<PathBuf>,
        /// Az opcionális ErbiumClient.dll-t is a készlet részének számolja
        #[arg(long)]
        with_client: bool,
    },
    /// MongoDB és Reload Backend indítása a készletből
    Start {
        /// B1 készletmappa (alapból: STARLESS_B1_ROOT vagy a repó melletti starless-b1)
        #[arg(long, value_name = "MAPPA")]
        kit_dir: Option<PathBuf>,
    },
    /// A készlet által indított MongoDB és Reload Backend leállítása
    Stop {
        /// B1 készletmappa (alapból: STARLESS_B1_ROOT vagy a repó melletti starless-b1)
        #[arg(long, value_name = "MAPPA")]
        kit_dir: Option<PathBuf>,
    },
}

/// Resolves `--kit-dir` or falls back to auto-detection.
fn resolve_kit_dir(kit_dir: Option<PathBuf>) -> Result<LocalKit, String> {
    if let Some(path) = kit_dir {
        return Ok(LocalKit::new(path));
    }
    detect_kit_dir()
        .map(LocalKit::new)
        .ok_or_else(|| {
            "Nem található a B1 készlet (starless-b1). Add meg a --kit-dir opcióval, vagy állítsd be a STARLESS_B1_ROOT környezeti változót.".to_string()
        })
}

fn print_local_steps(steps: &[String]) {
    for step in steps {
        println!("  {step}");
    }
}

/// Builds the DLL list for the `inject` command from `--kit-dir` or `--dll`.
fn resolve_inject_dlls(
    dll: &[PathBuf],
    kit_dir: Option<&Path>,
    with_client: bool,
) -> Result<Vec<PathBuf>, String> {
    if let Some(kit_dir) = kit_dir {
        return Ok(kit_dll_paths(kit_dir, with_client));
    }
    if with_client {
        return Err("A --with-client csak --kit-dir mellett használható.".to_string());
    }
    if dll.is_empty() {
        return Err(
            "Adj meg legalább egy DLL-t (--dll <útvonal>), vagy egy B1 készletmappát (--kit-dir <mappa>)."
                .to_string(),
        );
    }
    Ok(dll.to_vec())
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Target => {
            let info = target_build_info();
            println!(
                "Starless célverzió: {} ({}, CL {})",
                info.id, info.season_name, info.cl
            );
            println!("Unreal Engine: {}", info.unreal);
            println!("Platformok: {}", info.platforms.join(", "));
        }
        Commands::Scan { path } => {
            if !path.exists() {
                eprintln!("A megadott útvonal nem létezik: {}", path.display());
                return ExitCode::from(2);
            }
            match guess_build_id(&path) {
                Some(id) => {
                    let mark = if is_target_build(&id) {
                        "  <- Starless célverzió!"
                    } else {
                        ""
                    };
                    println!("Felismert verzió: {}{}", id, mark);
                }
                None => {
                    println!(
                        "Nem sikerült verziót felismerni az útvonalból: {}",
                        path.display()
                    );
                    println!("Tipp: nevezd el a mappát például így: Fortnite-13.40");
                    return ExitCode::from(1);
                }
            }
        }
        Commands::Doctor => {
            println!("Starless doctor");
            println!("- Célverzió: {}", TARGET_BUILD);
            println!("- Rust környezet: rendben (ez a program fut)");
            println!(
                "- További ellenőrzések (Fortnite build, backend, redirect) a launcherben lesznek."
            );
        }
        Commands::News { lang, limit } => {
            let catalog = news_catalog();
            let prefix = if lang == "en" { "en/news" } else { "hu/hirek" };
            println!(
                "Starless hírek – {} db, frissítve: {}",
                catalog.items.len(),
                catalog.updated
            );
            for item in catalog.items.iter().take(limit) {
                println!(
                    "- {} [{}] {}",
                    item.date,
                    item.tag.pick(&lang),
                    item.title.pick(&lang)
                );
                println!("  /{prefix}/{}", item.slug_for(&lang));
            }
            if limit < catalog.items.len() {
                println!(
                    "(további {} hír: `starless news --limit {}`)",
                    catalog.items.len() - limit,
                    catalog.items.len()
                );
            }
        }
        Commands::Inject {
            process,
            pid,
            dll,
            kit_dir,
            with_client,
            wait,
            delay,
        } => {
            let dlls = match resolve_inject_dlls(&dll, kit_dir.as_deref(), with_client) {
                Ok(dlls) => dlls,
                Err(message) => {
                    eprintln!("Hiba: {message}");
                    return ExitCode::from(2);
                }
            };
            // Validate every path before the first injection so a typo cannot
            // leave the game with only half of the DLLs loaded.
            let dlls: Vec<PathBuf> = match dlls.iter().map(|path| resolve_dll_path(path)).collect()
            {
                Ok(resolved) => resolved,
                Err(error) => {
                    eprintln!("Hiba: {error}");
                    return ExitCode::from(1);
                }
            };

            let target = match resolve_inject_target(pid, &process, Duration::from_secs(wait)) {
                Ok(target) => target,
                Err(error) => {
                    eprintln!("Hiba: {error}");
                    return ExitCode::from(1);
                }
            };

            if delay > 0 {
                println!("Várakozás {delay} másodpercet az injektálás előtt...");
                std::thread::sleep(Duration::from_secs(delay));
            }

            if pid.is_some() {
                println!("Célfolyamat: PID {target}");
            } else {
                println!("Célfolyamat: {process} (PID {target})");
            }

            for dll_path in &dlls {
                match inject_dll(target, dll_path) {
                    Ok(report) => {
                        let name = report
                            .dll
                            .file_name()
                            .unwrap_or(report.dll.as_os_str())
                            .to_string_lossy();
                        println!("[ok] {name} betöltve (PID {})", report.pid);
                    }
                    Err(error) => {
                        eprintln!("[hiba] {error}");
                        return ExitCode::from(1);
                    }
                }
            }
            println!("Kész: {} DLL betöltve.", dlls.len());
        }
        Commands::Local { action } => {
            let result = match action {
                LocalCommands::Status {
                    kit_dir,
                    with_client,
                } => resolve_kit_dir(kit_dir).map(|kit| {
                    let status = local_status(Some(kit.root()), with_client);
                    println!("Starless Local – B1 készlet");
                    println!("  Készletmappa: {}", kit.root().display());
                    if status.kit_exists {
                        println!("  Készlet: megvan");
                    } else {
                        println!("  Készlet: a mappa nem található");
                    }
                    if status.missing.is_empty() {
                        println!("  Hiányzó elemek: nincs (a készlet teljes)");
                    } else {
                        println!("  Hiányzó elemek: {}", status.missing.join(", "));
                    }
                    println!(
                        "  MongoDB 127.0.0.1:{}: {}",
                        LOCAL_MONGODB_PORT,
                        match (status.mongodb_running, status.mongod_pid) {
                            (true, Some(pid)) => format!("fut (PID {pid})"),
                            (true, None) => "fut".to_string(),
                            (false, _) => "áll".to_string(),
                        }
                    );
                    println!(
                        "  Reload Backend 127.0.0.1:{}: {}",
                        LOCAL_BACKEND_PORT,
                        if status.backend_healthy {
                            match status.backend_pid {
                                Some(pid) => format!("fut, egészséges (PID {pid})"),
                                None => "fut, egészséges".to_string(),
                            }
                        } else if status.backend_port_open {
                            "a port foglalt, de nem válaszol".to_string()
                        } else {
                            "áll".to_string()
                        }
                    );
                    println!(
                        "  XMPP + matchmaker ({LOCAL_XMPP_PORT}): {}",
                        if status.xmpp_port_open {
                            "figyel"
                        } else {
                            "áll"
                        }
                    );
                    println!(
                        "  Szolgáltatások: {}",
                        if status.services_running {
                            "futnak"
                        } else {
                            "állnak"
                        }
                    );
                }),
                LocalCommands::Start { kit_dir } => resolve_kit_dir(kit_dir).and_then(|kit| {
                    let report = start_local_backend(&kit).map_err(|error| error.to_string())?;
                    print_local_steps(&report.steps);
                    Ok(())
                }),
                LocalCommands::Stop { kit_dir } => resolve_kit_dir(kit_dir).and_then(|kit| {
                    let report = stop_local_backend(&kit).map_err(|error| error.to_string())?;
                    print_local_steps(&report.steps);
                    Ok(())
                }),
            };
            if let Err(message) = result {
                eprintln!("Hiba: {message}");
                return ExitCode::from(1);
            }
        }
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inject_dll_list_comes_from_kit_dir_or_flags() {
        let kit = Path::new(r"C:\starless-b1\dist");
        assert_eq!(
            resolve_inject_dlls(&[], Some(kit), false).expect("kit dlls"),
            vec![kit.join("Tellurium.dll"), kit.join("Erbium.dll")]
        );
        assert_eq!(
            resolve_inject_dlls(&[], Some(kit), true).expect("kit dlls with client"),
            vec![
                kit.join("Tellurium.dll"),
                kit.join("Erbium.dll"),
                kit.join("ErbiumClient.dll")
            ]
        );

        let custom = vec![PathBuf::from("a.dll"), PathBuf::from("b.dll")];
        assert_eq!(
            resolve_inject_dlls(&custom, None, false).expect("explicit dlls"),
            custom
        );

        assert!(resolve_inject_dlls(&[], None, false).is_err());
        assert!(resolve_inject_dlls(&[], None, true).is_err());
    }
}
