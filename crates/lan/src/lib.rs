//! Gastgeber für Auenwacht-Partien im lokalen Netzwerk. Siehe `README.md`.

mod api;
mod crypto;
mod delta;
mod direct;
mod error;
mod network;
mod room;
mod secret;
mod server;

use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use tokio::sync::oneshot;
use tokio::time::MissedTickBehavior;

pub use api::{PROTOCOL, edition};
use axum::{http::Uri, serve::ListenerExt};
use room::Room;
use server::SharedRoom;
pub use server::use_pages;

/// Bevorzugter Port, damit eine einmal erteilte Firewall-Freigabe weiter passt.
const PREFERRED_PORT: u16 = 28470;
const TICK: Duration = Duration::from_millis(100);
const HINT: &str =
    "Spielt daheim im vertrauten Kreis. Wer mit Euch den Zugang teilt, kann die Briefe mitlesen.";
/// The game's https page. Guests open it with the room in the fragment.
const PAGES: &str = "https://mxzinke.github.io/auenwacht/";

/// Base address of the game's pages for guest links. `AUENWACHT_SEITE` points
/// elsewhere for tests, for example to `http://localhost:4173/`, which
/// browsers also count as a secure origin.
pub fn pages() -> String {
    std::env::var("AUENWACHT_SEITE")
        .ok()
        .and_then(|given| page(&given))
        .unwrap_or_else(|| PAGES.to_owned())
}

/// A secure origin without credentials, query or fragment.
fn page(given: &str) -> Option<String> {
    if given.len() > 200 || given.contains('#') {
        return None;
    }
    let uri: Uri = given.parse().ok()?;
    let authority = uri.authority()?;
    let secure = match uri.scheme_str()? {
        "https" => true,
        "http" => matches!(authority.host(), "localhost" | "127.0.0.1"),
        _ => false,
    };
    if !secure || authority.as_str().contains('@') || uri.query().is_some() {
        return None;
    }
    Some(format!("{}/", given.trim_end_matches('/')))
}

/// Eine offene Partie. `Drop` schließt den Port und beendet den Server-Thread.
pub struct Host {
    room: SharedRoom,
    port: u16,
    code: String,
    host_key: String,
    /// The guest's link to the https page, if a UDP port could be opened.
    link: Option<String>,
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Host {
    /// Eröffnet eine Partie für zwei Spieler und nimmt Verbindungen aus dem
    /// lokalen Netzwerk an.
    pub fn start() -> Result<Self, String> {
        Self::open(auenwacht_engine::Landscape::Forst, 60)
    }

    /// Eröffnet eine Partie auf der gewählten Karte mit einer Aufbauphase.
    pub fn open(land: auenwacht_engine::Landscape, seconds: u32) -> Result<Self, String> {
        Self::with_rules(land, seconds, false)
    }

    /// Die Bannermehrheit ist ein zusätzlicher Siegweg. Das Burgtor bleibt
    /// in beiden Varianten ein gültiges Ziel.
    pub fn with_rules(
        land: auenwacht_engine::Landscape,
        seconds: u32,
        banners: bool,
    ) -> Result<Self, String> {
        let code = secret::new_code()?;
        let host_key = secret::new_key()?;
        let game = auenwacht_engine::Game::duel_with(land, seconds, banners);
        let mut room = Room::new(
            Box::new(game),
            code.clone(),
            host_key.clone(),
            Instant::now(),
        );

        let (listener, port) = listen()
            .map_err(|_| "Der Bote findet keinen Weg. Prüft den Zugang daheim.".to_owned())?;
        let gate = direct::Gate::open(&network::lan_addresses(), port)?;
        let link = gate
            .as_ref()
            .map(|gate| format!("{}#gast={}", pages(), gate.token()));
        if let (Some(gate), Some(link)) = (&gate, &link) {
            room.admit(gate.password().to_owned(), link.clone());
        }
        let room = Arc::new(Mutex::new(room));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| "Der Herold kann den Zweikampf nicht eröffnen.".to_owned())?;
        let (stop, stopped) = oneshot::channel();
        let shared = room.clone();
        let thread = std::thread::Builder::new()
            .name("auenwacht-lan".into())
            .spawn(move || {
                // Das Ende der Laufzeit schließt auch noch offene Verbindungen.
                runtime.block_on(async {
                    tokio::select! {
                        _ = stopped => {}
                        () = run_clock(&shared) => {}
                        () = open_gate(gate, shared.clone()) => {}
                        result = serve(listener, shared.clone()) => {
                            if result.is_err() {
                                eprintln!("Der Herold musste den Zweikampf abbrechen.");
                            }
                        }
                    }
                });
            })
            .map_err(|_| "Der Herold kann den Zweikampf nicht eröffnen.".to_owned())?;

        Ok(Self {
            room,
            port,
            code,
            host_key,
            link,
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    /// Zugangsdaten als JSON: `{urls, code, hostKey, hint, link}`. Ohne
    /// Netzwerk ist `urls` leer und `link` null.
    pub fn info(&self) -> String {
        let urls: Vec<String> = network::lan_addresses()
            .into_iter()
            .map(|ip| format!("http://{ip}:{}/", self.port))
            .collect();
        serde_json::json!({
            "urls": urls,
            "code": self.code,
            "hostKey": self.host_key,
            "hint": HINT,
            "link": self.link,
        })
        .to_string()
    }

    /// Link zur https-Seite für den Gastgeber selbst, mit seinem Schlüssel.
    /// So spielt auch der erste Platz über den Datenkanal, von jedem Gerät im Haus.
    pub fn host_link(&self) -> Option<String> {
        self.link
            .as_ref()
            .map(|link| format!("{link}:{}", self.host_key))
    }

    /// Wie `POST /api/frame`, nur ohne Umweg über das Netzwerk.
    pub fn frame(&self, request: &str) -> Result<String, String> {
        api::with_room(&self.room, |room| room.frame(request, Instant::now()))
            .map_err(|error| error.message)
    }

    /// Adresse für den Browser des Gastgebers auf diesem Rechner.
    pub fn local_url(&self) -> String {
        format!("http://127.0.0.1:{}/#host={}", self.port, self.host_key)
    }

    /// Ob die Webseite beim Bauen eingebettet wurde. Ohne sie kann kein Gast spielen.
    pub fn has_website(&self) -> bool {
        server::has_website()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn listen() -> std::io::Result<(TcpListener, u16)> {
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, PREFERRED_PORT))
        .or_else(|_| TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    Ok((listener, port))
}

async fn serve(listener: TcpListener, room: SharedRoom) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::from_std(listener)?;
    let app = server::router(room).into_make_service_with_connect_info::<SocketAddr>();
    // Kleine Briefe sollen nicht auf den nächsten warten.
    let listener = listener.tap_io(|stream| {
        let _ = stream.set_nodelay(true);
    });
    axum::serve(listener, app).await
}

/// The data channel for guests on the https page. Should it ever end, HTTP
/// and the clock carry on.
async fn open_gate(gate: Option<direct::Gate>, room: SharedRoom) {
    if let Some(gate) = gate {
        gate.run(room).await;
    }
    std::future::pending().await
}

/// Taktet die Partie. Nach einem Aussetzer, etwa im Ruhezustand, holt sie die
/// verpasste Zeit nicht nach.
async fn run_clock(room: &Mutex<Room>) {
    let mut interval = tokio::time::interval(TICK);
    interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        interval.tick().await;
        if let Ok(mut room) = room.lock() {
            room.tick(Instant::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::page;

    #[test]
    fn guests_are_only_sent_to_secure_pages() {
        for (given, address) in [
            ("https://burg.example/spiel", "https://burg.example/spiel/"),
            ("https://burg.example/", "https://burg.example/"),
            ("http://localhost:4173", "http://localhost:4173/"),
            ("http://127.0.0.1:4173/", "http://127.0.0.1:4173/"),
        ] {
            assert_eq!(page(given).as_deref(), Some(address), "{given}");
        }
        for given in [
            "",
            "burg.example",
            "http://burg.example/",
            "http://localhost:4173@burg.example/",
            "http://localhost.burg.example/",
            "https://ich@burg.example/",
            "https://burg.example/?a=1",
            "https://burg.example/#gast=1",
            "ftp://localhost/",
            "https://burg example/",
        ] {
            assert_eq!(page(given), None, "{given}");
        }
    }
}
