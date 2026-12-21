//! Eröffnet eine Partie für zwei Browser, ohne die Desktop-App.

use auenwacht_lan::Host;

fn main() -> Result<(), String> {
    let host = Host::start()?;
    let info: serde_json::Value = serde_json::from_str(&host.info()).map_err(|e| e.to_string())?;

    println!("Auenwacht ist im lokalen Netzwerk geöffnet.\n");
    if !host.has_website() {
        println!(
            "Achtung: Die Webseite fehlt. Führe erst `npm run build` aus und baue dann neu.\n"
        );
    }
    println!(
        "Gastgeber, nur auf diesem Rechner öffnen:\n  {}\n",
        host.local_url()
    );
    println!("Mitspieler:");
    for url in info["urls"].as_array().into_iter().flatten() {
        println!("  {}", url.as_str().unwrap_or_default());
    }
    if info["urls"].as_array().is_none_or(Vec::is_empty) {
        println!("  Keine lokale Netzwerkadresse gefunden. Ist der Rechner verbunden?");
    }
    println!("  Code: {}\n", info["code"].as_str().unwrap_or_default());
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
        .map_err(|e| format!("Das Programm kann nicht auf Strg+C warten: {e}"))
}
