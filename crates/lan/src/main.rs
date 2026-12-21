//! Eröffnet eine Partie für zwei Browser, ohne die Desktop-App.

use auenwacht_lan::Host;

fn main() -> Result<(), String> {
    let mut land = auenwacht_engine::Landscape::Forst;
    let mut seconds = 60;
    let mut banners = false;
    let mut args = std::env::args().skip(1);
    while let Some(key) = args.next() {
        match key.as_str() {
            "-h" | "--help" => {
                println!(
                    "auenwacht-lan [--karte aue|forst] [--modus burg|banner] [--ruhe SEKUNDEN]"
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
            _ => {
                return Err(format!(
                    "Der Herold kennt die Weisung {key} nicht. --help nennt Euch die Möglichkeiten."
                ));
            }
        }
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
    println!(
        "Für den Herrn von Auenwacht · Behaltet diesen Brief für Euch\n  {}\n",
        host.local_url()
    );
    println!("Für Euren Gast in Rotenfels");
    for url in info["urls"].as_array().into_iter().flatten() {
        println!("  {}", url.as_str().unwrap_or_default());
    }
    if info["urls"].as_array().is_none_or(Vec::is_empty) {
        println!("  Der Bote findet keine Anschrift. Prüft den Zugang daheim.");
    }
    println!("  Losung · {}\n", info["code"].as_str().unwrap_or_default());
    println!("{}", info["hint"].as_str().unwrap_or_default());
    println!("Strg+C beendet die Partie.");

    wait_for_ctrl_c()?;
    drop(host);
    println!("\nDie Partie ist geschlossen.");
    Ok(())
}

fn wait_for_ctrl_c() -> Result<(), String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .and_then(|runtime| runtime.block_on(tokio::signal::ctrl_c()))
        .map_err(|_| "Der Herold kann das Zeichen zum Schließen nicht vernehmen.".into())
}
