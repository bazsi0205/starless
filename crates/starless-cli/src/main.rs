use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use starless_core::{
    guess_build_id, is_target_build, news_catalog, target_build_info, TARGET_BUILD,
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
    }

    ExitCode::SUCCESS
}
