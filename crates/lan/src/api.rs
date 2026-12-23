//! Die gemeinsame Schicht für HTTP und den Datenkanal. Beide Wege rufen
//! dieselben Anfragen auf derselben Sitzung auf, also gibt es jede Losung,
//! jeden Platz und jeden Schlüssel nur einmal.

use std::net::IpAddr;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use axum::http::StatusCode;
use serde::Deserialize;

use crate::error::ApiError;
use crate::room::Room;

/// Aufbau der Nachrichten im Datenkanal. Steigt bei jeder inkompatiblen Änderung.
pub const PROTOCOL: u32 = 1;

/// Die Ausgabe der Regeln. Gast und Gastgeber müssen genau übereinstimmen,
/// denn der Gast prüft Bauplätze mit seiner eigenen Engine vor.
/// `AUENWACHT_AUSGABE` gibt für Proben eine andere vor.
pub fn edition() -> &'static str {
    static EDITION: OnceLock<String> = OnceLock::new();
    EDITION.get_or_init(|| {
        std::env::var("AUENWACHT_AUSGABE")
            .ok()
            .filter(|v| !v.is_empty() && v.len() <= 32 && v.bytes().all(|b| b.is_ascii_graphic()))
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned())
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `{"code"}` → `{"key","side"}`: nimmt einen Platz ein.
    Join,
    /// Befehle hin, Spielstand zurück. Aufbau siehe `README.md`.
    Frame,
    /// `{"code"}` → `{"link"}`: der Weg zur https-Seite für eine getippte Anschrift.
    Invite,
}

impl Route {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "join" => Some(Self::Join),
            "frame" => Some(Self::Frame),
            "invite" => Some(Self::Invite),
            _ => None,
        }
    }
}

#[derive(Deserialize)]
struct CodeRequest {
    code: String,
}

/// Beantwortet eine Anfrage mit JSON, gleich über welchen Weg sie kam.
pub fn answer(
    room: &Mutex<Room>,
    route: Route,
    body: &str,
    peer: IpAddr,
    now: Instant,
) -> Result<String, ApiError> {
    let code = || {
        serde_json::from_str::<CodeRequest>(body)
            .map(|request| request.code)
            .map_err(|_| ApiError::new(StatusCode::BAD_REQUEST, "Nennt die Losung."))
    };
    match route {
        Route::Join => {
            let code = code()?;
            let reply = with_room(room, |room| room.join(&code, peer, now))?;
            Ok(serde_json::json!({ "key": reply.key, "side": reply.side }).to_string())
        }
        Route::Frame => with_room(room, |room| room.frame(body, now)),
        Route::Invite => {
            let code = code()?;
            let link = with_room(room, |room| room.invite(&code, peer, now))?;
            Ok(serde_json::json!({ "link": link }).to_string())
        }
    }
}

#[derive(Deserialize)]
struct Hello {
    protocol: u32,
    edition: String,
}

/// Der Gruß im Datenkanal. Die Antwort nennt immer die eigenen Ausgaben,
/// damit der Gast sagen kann, wer aktualisieren muss.
pub fn greet(body: &str) -> Result<(String, bool), ApiError> {
    let hello: Hello = serde_json::from_str(body)
        .map_err(|_| ApiError::new(StatusCode::BAD_REQUEST, "Der Gruß war nicht lesbar."))?;
    let accepted = hello.protocol == PROTOCOL && hello.edition == edition();
    let reply = serde_json::json!({
        "protocol": PROTOCOL,
        "edition": edition(),
        "accepted": accepted,
    });
    Ok((reply.to_string(), accepted))
}

/// Führt `action` auf der Sitzung aus. Ein Absturz der Engine vergiftet die
/// Sperre, danach bekommt jeder Spieler diese Meldung statt eines Hängers.
pub fn with_room<T>(
    room: &Mutex<Room>,
    action: impl FnOnce(&mut Room) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    let mut room = room.lock().map_err(|_| {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Der Bote ist ausgeblieben. Ladet Euren Gast erneut ein.",
        )
    })?;
    action(&mut room)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_same_edition_is_greeted() {
        let hello =
            |p: u32, e: &str| greet(&serde_json::json!({"protocol": p, "edition": e}).to_string());
        assert!(hello(PROTOCOL, edition()).unwrap().1);
        let (reply, accepted) = hello(PROTOCOL, "0.0.1").unwrap();
        assert!(!accepted);
        assert!(reply.contains(edition()));
        assert!(!hello(PROTOCOL + 1, edition()).unwrap().1);
        assert_eq!(greet("[]").unwrap_err().status, StatusCode::BAD_REQUEST);
    }
}
