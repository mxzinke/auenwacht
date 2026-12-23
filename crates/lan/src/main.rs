//! Eröffnet eine Partie für zwei Browser, ohne die Desktop-App. Die
//! Desktop-App startet dasselbe Programm mit `--json`, solange ein Raum offen ist.

use auenwacht_lan::Host;
use std::io::{Read, Write};

fn main() -> Result<(), String> {
    let mut land = auenwacht_engine::Landscape::Forst;
    let mut seconds = 60;
    let mut banners = false;
    let mut json = false;
    let mut pages = false;
    let mut args = std::env::args().skip(1);
    while let Some(key) = args.next() {
        match key.as_str() {
            "-h" | "--help" => {
                println!(
                    "auenwacht-lan [--karte aue|forst] [--modus burg|banner] [--ruhe SEKUNDEN] [--seiten ORDNER]"
                );
                println!(
                    "Ohne weitere Weisung beginnt das Burgduell im Königsforst mit einer Minute Burgfrieden."
                );
                return Ok(());
            }
            "--karte" => land = auenwacht_engine::landscape(&args.next().unwrap_or_default())?,
            "--modus" => {
                banners = match args.next().as_deref() {
                    Some("burg") => false,
                    Some("banner") => true,
                    _ => return Err("Wählt burg oder banner.".into()),
                }
            }
            "--ruhe" => {
                seconds = args
                    .next()
                    .and_then(|v| v.parse::<u32>().ok())
                    .filter(|n| *n <= 1800)
                    .ok_or("Wählt eine Dauer von 0 bis 1800 Sekunden.")?
            }
            "--seiten" => {
                auenwacht_lan::use_pages(std::path::Path::new(&args.next().unwrap_or_default()))?;
                pages = true;
            }
            // For the desktop app: one line of JSON, then open until stdin closes.
            "--json" => json = true,
            _ => {
                return Err(format!(
                    "Der Herold kennt die Weisung {key} nicht. --help nennt Euch die Möglichkeiten."
                ));
            }
        }
    }
    // Without embedded pages, the release archives carry them in `web` next to the program.
    if !pages && !cfg!(feature = "embed") {
        let beside = std::env::current_exe().map(|exe| exe.with_file_name("web"));
        let _ = beside.map(|dir| auenwacht_lan::use_pages(&dir));
    }
    if json {
        return desktop(land, seconds, banners);
    }
    let host = Host::with_rules(land, seconds, banners)?;
    let info: serde_json::Value = serde_json::from_str(&host.info()).map_err(|e| e.to_string())?;

    println!("Auenwacht öffnet die Tore zum Zweikampf.\n");
    println!(
        "{} · {} · {} Sekunden Burgfrieden",
        if banners { "Bannerwacht" } else { "Burgduell" },
        if land == auenwacht_engine::Landscape::Forst {
            "Königsforst"
        } else {
            "Flussaue"
        },
        seconds
    );
    if !host.has_website() {
        println!("Der Einladung fehlen Seiten. Holt Euch eine vollständige Ausgabe.\n");
    }
    // Both seats can play from any device in the house over the https page.
    // The local address is for a browser on this very machine.
    println!("Für den Herrn von Auenwacht · Behaltet diesen Brief für Euch");
    if let Some(link) = host.host_link() {
        println!("  {link}");
    }
    println!("  Auf diesem Rechner: {}\n", host.local_url());
    println!("Für Euren Gast in Rotenfels");
    match info["link"].as_str() {
        Some(link) => println!("  {link}"),
        None => println!("  Der Bote findet keine Anschrift. Prüft den Zugang daheim."),
    }
    let typed: Vec<&str> = info["urls"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|url| url.as_str())
        .map(|url| url.trim_start_matches("http://").trim_end_matches('/'))
        .collect();
    if !typed.is_empty() {
        println!("  Oder getippt: {}", typed.join(" · "));
    }
    println!("  Losung · {}\n", info["code"].as_str().unwrap_or_default());
    println!("{}", info["hint"].as_str().unwrap_or_default());
    println!("Strg+C beendet die Partie.");

    wait_for_ctrl_c()?;
    drop(host);
    println!("\nDie Partie ist geschlossen.");
    Ok(())
}

/// The room lives exactly as long as the app that opened it: a closed pipe
/// ends it, also after a crash.
fn desktop(land: auenwacht_engine::Landscape, seconds: u32, banners: bool) -> Result<(), String> {
    let opened = Host::with_rules(land, seconds, banners).and_then(|host| {
        if host.has_website() {
            Ok(host)
        } else {
            Err("Der Einladungsbrief fehlt. Holt Euch eine vollständige Ausgabe.".into())
        }
    });
    let line = match &opened {
        Ok(host) => {
            let mut info: serde_json::Value =
                serde_json::from_str(&host.info()).map_err(|e| e.to_string())?;
            info["local"] = host.local_url().into();
            info
        }
        Err(error) => serde_json::json!({ "error": error }),
    };
    let mut out = std::io::stdout();
    writeln!(out, "{line}")
        .and_then(|()| out.flush())
        .map_err(|e| e.to_string())?;
    let host = opened?;
    let _ = std::io::stdin().read_to_end(&mut Vec::new());
    drop(host);
    Ok(())
}

fn wait_for_ctrl_c() -> Result<(), String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .and_then(|runtime| runtime.block_on(tokio::signal::ctrl_c()))
        .map_err(|_| "Der Herold kann das Zeichen zum Schließen nicht vernehmen.".into())
}
