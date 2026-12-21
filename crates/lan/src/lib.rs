//! Gastgeber für Auenwacht-Partien im lokalen Netzwerk. Siehe `README.md`.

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

use room::Room;
use server::SharedRoom;

/// Bevorzugter Port, damit eine einmal erteilte Firewall-Freigabe weiter passt.
const PREFERRED_PORT: u16 = 28470;
const TICK: Duration = Duration::from_millis(100);
const HINT: &str =
    "Spielt daheim im vertrauten Kreis. Wer mit Euch den Zugang teilt, kann die Briefe mitlesen.";

/// Eine offene Partie. `Drop` schließt den Port und beendet den Server-Thread.
pub struct Host {
    room: SharedRoom,
    port: u16,
    code: String,
    host_key: String,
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
        let mut game = auenwacht_engine::Game::new(auenwacht_engine::Mode::Duel, land);
        if banners {
            game = game.with_banners();
        }
        game.truce = seconds.min(1800) * auenwacht_engine::HZ;
        game.log[0].text = format!(
            "{} · {} Sekunden Aufbauzeit",
            if banners { "Bannerwacht" } else { "Burgduell" },
            seconds.min(1800)
        );
        let room = Room::new(
            Box::new(game),
            code.clone(),
            host_key.clone(),
            Instant::now(),
        );
        let room = Arc::new(Mutex::new(room));

        let (listener, port) = listen()
            .map_err(|_| "Der Bote findet keinen Weg. Prüft den Zugang daheim.".to_owned())?;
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
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    /// Zugangsdaten als JSON: `{urls, code, hostKey, hint}`. Ohne Netzwerk ist
    /// `urls` leer.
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
        })
        .to_string()
    }

    /// Wie `POST /api/frame`, nur ohne Umweg über das Netzwerk.
    pub fn frame(&self, request: &str) -> Result<String, String> {
        server::with_room(&self.room, |room| room.frame(request, Instant::now()))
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
    axum::serve(listener, app).await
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
