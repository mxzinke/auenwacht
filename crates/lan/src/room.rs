//! Spielregeln der Sitzung: Plätze, Anmeldung, Pausen und Befehlspakete. Kennt
//! weder HTTP noch die Systemzeit, jede Methode bekommt den Zeitpunkt übergeben.

use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::value::RawValue;

use crate::error::ApiError;
use crate::secret;

/// Plätze einer Partie. Für größere Partien reichen dieser Wert und eine
/// Simulation, die ebenso viele Seiten kennt.
const SEATS: usize = 2;
/// So lange darf ein Spieler schweigen, bevor die Partie pausiert.
const ABSENCE_LIMIT: Duration = Duration::from_secs(5);
/// Größte Anfrage in Bytes, gültig für HTTP und den lokalen Aufruf.
pub const MAX_REQUEST_BYTES: usize = 64 * 1024;
const MAX_COMMANDS: usize = 256;
const MAX_FAILED_JOINS: u32 = 10;
const FAILED_JOIN_WINDOW: Duration = Duration::from_secs(60);

/// Was die Sitzung von der Spiel-Engine braucht.
pub trait Simulation: Send {
    fn step(&mut self);
    fn command(&mut self, side: usize, command: Value) -> Result<(), String>;
    /// Spielstand als JSON-Objekt.
    fn snapshot(&self) -> String;
}

impl Simulation for auenwacht_engine::Game {
    fn step(&mut self) {
        auenwacht_engine::Game::step(self, 1);
    }

    fn command(&mut self, side: usize, command: Value) -> Result<(), String> {
        let command: auenwacht_engine::Command = serde_json::from_value(command)
            .map_err(|_| "Diesen Befehl kennt das Spiel nicht.".to_owned())?;
        auenwacht_engine::Game::command(self, side, command)
    }

    fn snapshot(&self) -> String {
        auenwacht_engine::Game::snapshot(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Waiting,
    Playing,
    Paused,
}

#[derive(Deserialize)]
struct FrameRequest {
    key: String,
    seq: u64,
    commands: Vec<Value>,
}

#[derive(Serialize)]
struct FrameReply<'a> {
    state: Box<RawValue>,
    side: usize,
    status: Status,
    ack: u64,
    errors: &'a [String],
}

#[derive(Debug, Serialize)]
pub struct JoinReply {
    pub key: String,
    pub side: usize,
}

/// Ein belegter Platz.
struct Seat {
    key: String,
    /// Anmeldung oder letzter Frame. Schützt den Platz vor Übernahme.
    last_contact: Instant,
    /// Hat mit diesem Schlüssel schon einen Frame geholt.
    loaded: bool,
    ack: u64,
    /// Fehler des Pakets `ack`, damit eine Wiederholung dieselbe Antwort bekommt.
    errors: Vec<String>,
}

impl Seat {
    fn new(key: String, now: Instant) -> Self {
        Self {
            key,
            last_contact: now,
            loaded: false,
            ack: 0,
            errors: Vec::new(),
        }
    }

    fn in_contact(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.last_contact) < ABSENCE_LIMIT
    }
}

struct FailedJoins {
    count: u32,
    since: Instant,
}

pub struct Room {
    game: Box<dyn Simulation>,
    code: String,
    /// Platz 0 gehört dem Gastgeber und ist immer belegt.
    seats: [Option<Seat>; SEATS],
    started: bool,
    failed_joins: HashMap<IpAddr, FailedJoins>,
}

impl Room {
    pub fn new(game: Box<dyn Simulation>, code: String, host_key: String, now: Instant) -> Self {
        let mut seats = [const { None }; SEATS];
        seats[0] = Some(Seat::new(host_key, now));
        Self {
            game,
            code,
            seats,
            started: false,
            failed_joins: HashMap::new(),
        }
    }

    /// Rechnet einen Tick weiter, sofern alle Spieler da sind.
    pub fn tick(&mut self, now: Instant) {
        if self.status(now) == Status::Playing {
            self.game.step();
        }
    }

    /// Vergibt einen freien oder verlassenen Platz. Der neue Schlüssel macht den
    /// alten ungültig, und die Zählung der Befehlspakete beginnt wieder bei 1.
    pub fn join(&mut self, code: &str, peer: IpAddr, now: Instant) -> Result<JoinReply, ApiError> {
        self.check_code(code, peer, now)?;
        let side = self
            .seats
            .iter()
            .position(Option::is_none)
            .or_else(|| {
                (1..SEATS).find(|&i| self.seats[i].as_ref().is_some_and(|s| !s.in_contact(now)))
            })
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::CONFLICT,
                    "Der Platz ist belegt. Nach einem Verbindungsabbruch wird er in wenigen Sekunden wieder frei.",
                )
            })?;
        let key =
            secret::new_key().map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, e))?;
        self.seats[side] = Some(Seat::new(key.clone(), now));
        Ok(JoinReply { key, side })
    }

    /// Bearbeitet eine Frame-Anfrage und liefert die Antwort als JSON.
    pub fn frame(&mut self, request: &str, now: Instant) -> Result<String, ApiError> {
        let request = parse_frame(request)?;
        let side = self
            .seats
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| s.key == request.key))
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::UNAUTHORIZED,
                    "Die Anmeldung ist nicht mehr gültig. Bitte tritt der Partie neu bei.",
                )
            })?;
        let seat = self.seats[side]
            .as_mut()
            .expect("Platz wurde eben gefunden");
        seat.last_contact = now;
        seat.loaded = true;
        self.started |= self.everyone_present(now);
        let status = self.status(now);

        let seat = self.seats[side]
            .as_mut()
            .expect("Platz wurde eben gefunden");
        let gap;
        let errors: &[String] = if request.seq == 0 || request.seq < seat.ack {
            &[]
        } else if request.seq == seat.ack {
            &seat.errors
        } else if request.seq == seat.ack + 1 {
            seat.errors = run_commands(&mut *self.game, side, status, request.commands);
            seat.ack = request.seq;
            &seat.errors
        } else {
            gap = [format!(
                "Befehlspaket {} kam außer der Reihe. Erwartet wird Paket {}.",
                request.seq,
                seat.ack + 1
            )];
            &gap
        };

        let state = RawValue::from_string(self.game.snapshot()).map_err(internal)?;
        serde_json::to_string(&FrameReply {
            state,
            side,
            status,
            ack: seat.ack,
            errors,
        })
        .map_err(internal)
    }

    fn check_code(&mut self, code: &str, peer: IpAddr, now: Instant) -> Result<(), ApiError> {
        self.failed_joins
            .retain(|_, f| now.saturating_duration_since(f.since) < FAILED_JOIN_WINDOW);
        if self
            .failed_joins
            .get(&peer)
            .is_some_and(|f| f.count >= MAX_FAILED_JOINS)
        {
            return Err(ApiError::new(
                StatusCode::TOO_MANY_REQUESTS,
                "Zu viele falsche Codes. Bitte warte eine Minute.",
            ));
        }
        if secret::normalize_code(code) != self.code {
            let failed = self.failed_joins.entry(peer).or_insert(FailedJoins {
                count: 0,
                since: now,
            });
            failed.count += 1;
            return Err(ApiError::new(
                StatusCode::FORBIDDEN,
                "Der Code stimmt nicht. Der Gastgeber sieht den richtigen Code in seinem Spiel.",
            ));
        }
        self.failed_joins.remove(&peer);
        Ok(())
    }

    fn everyone_present(&self, now: Instant) -> bool {
        self.seats
            .iter()
            .all(|s| s.as_ref().is_some_and(|s| s.loaded && s.in_contact(now)))
    }

    fn status(&self, now: Instant) -> Status {
        match (self.started, self.everyone_present(now)) {
            (false, _) => Status::Waiting,
            (true, true) => Status::Playing,
            (true, false) => Status::Paused,
        }
    }
}

fn parse_frame(request: &str) -> Result<FrameRequest, ApiError> {
    if request.len() > MAX_REQUEST_BYTES {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Die Anfrage ist zu groß.",
        ));
    }
    let bad_request = |message: &str| ApiError::new(StatusCode::BAD_REQUEST, message);
    let request: FrameRequest = serde_json::from_str(request)
        .map_err(|_| bad_request("Die Anfrage hat nicht das erwartete Format."))?;
    if request.commands.len() > MAX_COMMANDS {
        return Err(bad_request("Zu viele Befehle in einem Paket."));
    }
    if (request.seq == 0) != request.commands.is_empty() {
        return Err(bad_request(
            "Pakete mit Befehlen zählen ab 1, Anfragen ohne Befehle tragen die Nummer 0.",
        ));
    }
    Ok(request)
}

fn run_commands(
    game: &mut dyn Simulation,
    side: usize,
    status: Status,
    commands: Vec<Value>,
) -> Vec<String> {
    let refusal = match status {
        Status::Waiting => "Die Partie beginnt, sobald alle Spieler verbunden sind.",
        Status::Paused => "Die Partie pausiert, bis alle Spieler wieder verbunden sind.",
        Status::Playing => {
            return commands
                .into_iter()
                .filter_map(|command| game.command(side, command).err())
                .collect();
        }
    };
    vec![refusal.to_owned()]
}

fn internal(error: serde_json::Error) -> ApiError {
    ApiError::new(
        StatusCode::INTERNAL_SERVER_ERROR,
        format!("Der Spielstand ließ sich nicht übertragen: {error}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const HOST: &str = "gastgeber";
    const PEER: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 168, 0, 7));

    /// Zählt Ticks und merkt sich jeden Befehl.
    #[derive(Default)]
    struct Recorder {
        ticks: u32,
        commands: Vec<(usize, Value)>,
    }

    impl Simulation for Recorder {
        fn step(&mut self) {
            self.ticks += 1;
        }

        fn command(&mut self, side: usize, command: Value) -> Result<(), String> {
            if command == "falsch" {
                return Err("geht nicht".into());
            }
            self.commands.push((side, command));
            Ok(())
        }

        fn snapshot(&self) -> String {
            json!({ "ticks": self.ticks, "commands": self.commands }).to_string()
        }
    }

    struct Fixture {
        room: Room,
        now: Instant,
    }

    impl Fixture {
        fn new() -> Self {
            let now = Instant::now();
            let room = Room::new(
                Box::<Recorder>::default(),
                "ABCDEF".into(),
                HOST.into(),
                now,
            );
            Self { room, now }
        }

        /// Beide Spieler sind verbunden, zurück kommt der Schlüssel des Gastes.
        fn playing() -> (Self, String) {
            let mut fixture = Self::new();
            let guest = fixture.join().unwrap().key;
            fixture.poll(HOST);
            assert_eq!(fixture.poll(&guest)["status"], "playing");
            (fixture, guest)
        }

        fn join(&mut self) -> Result<JoinReply, ApiError> {
            self.room.join("ABCDEF", PEER, self.now)
        }

        fn send(&mut self, key: &str, seq: u64, commands: Value) -> Value {
            let request = json!({ "key": key, "seq": seq, "commands": commands }).to_string();
            serde_json::from_str(&self.room.frame(&request, self.now).unwrap()).unwrap()
        }

        fn poll(&mut self, key: &str) -> Value {
            self.send(key, 0, json!([]))
        }

        fn pass(&mut self, seconds: u64) {
            self.now += Duration::from_secs(seconds);
        }

        fn rejects(&mut self, request: &str) -> StatusCode {
            self.room.frame(request, self.now).unwrap_err().status
        }
    }

    #[test]
    fn time_runs_only_after_both_players_loaded() {
        let mut f = Fixture::new();
        assert_eq!(f.poll(HOST)["status"], "waiting");
        let guest = f.join().unwrap();
        assert_eq!(guest.side, 1);
        assert_eq!(f.poll(HOST)["status"], "waiting");
        f.room.tick(f.now);
        assert_eq!(f.poll(HOST)["state"]["ticks"], 0);

        let reply = f.poll(&guest.key);
        assert_eq!(
            (&reply["status"], &reply["side"]),
            (&json!("playing"), &json!(1))
        );
        f.room.tick(f.now);
        assert_eq!(f.poll(HOST)["state"], f.poll(&guest.key)["state"]);
        assert_eq!(f.poll(HOST)["state"]["ticks"], 1);
    }

    #[test]
    fn either_absence_pauses_and_return_resumes() {
        let (mut f, guest) = Fixture::playing();
        for (stays, leaves) in [(HOST, guest.as_str()), (guest.as_str(), HOST)] {
            let before = f.poll(leaves)["state"]["ticks"].clone();
            f.pass(4);
            assert_eq!(f.poll(stays)["status"], "playing");
            f.pass(1);
            assert_eq!(f.poll(stays)["status"], "paused");
            f.room.tick(f.now);
            assert_eq!(f.poll(stays)["state"]["ticks"], before);
            assert_eq!(f.poll(leaves)["status"], "playing");
            f.room.tick(f.now);
            assert_ne!(f.poll(stays)["state"]["ticks"], before);
        }
    }

    #[test]
    fn retries_apply_once_and_repeat_the_answer() {
        let (mut f, guest) = Fixture::playing();
        let first = f.send(&guest, 1, json!(["bauen", "falsch"]));
        assert_eq!(first["ack"], 1);
        assert_eq!(first["errors"], json!(["geht nicht"]));
        assert_eq!(f.send(&guest, 1, json!(["bauen", "falsch"])), first);

        assert_eq!(f.send(&guest, 2, json!(["ernten"]))["ack"], 2);
        let late = f.send(&guest, 1, json!(["bauen", "falsch"]));
        assert_eq!(late["ack"], 2);
        assert_eq!(
            late["state"]["commands"],
            json!([[1, "bauen"], [1, "ernten"]])
        );
        assert_eq!(f.poll(&guest)["errors"], json!([]));
    }

    #[test]
    fn gaps_do_not_advance() {
        let (mut f, guest) = Fixture::playing();
        let reply = f.send(&guest, 3, json!(["bauen"]));
        assert_eq!(reply["ack"], 0);
        assert_eq!(reply["errors"].as_array().unwrap().len(), 1);
        assert_eq!(reply["state"]["commands"], json!([]));
    }

    #[test]
    fn each_player_counts_and_commands_separately() {
        let (mut f, guest) = Fixture::playing();
        f.send(HOST, 1, json!(["a"]));
        let reply = f.send(&guest, 1, json!(["b"]));
        assert_eq!(reply["state"]["commands"], json!([[0, "a"], [1, "b"]]));
    }

    #[test]
    fn commands_wait_for_all_players() {
        let mut f = Fixture::new();
        let reply = f.send(HOST, 1, json!(["bauen"]));
        assert_eq!(reply["ack"], 1);
        assert_eq!(reply["errors"].as_array().unwrap().len(), 1);
        assert_eq!(reply["state"]["commands"], json!([]));

        let (mut f, _) = Fixture::playing();
        f.pass(5);
        let reply = f.send(HOST, 1, json!(["bauen"]));
        assert_eq!(reply["status"], "paused");
        assert_eq!(reply["state"]["commands"], json!([]));
    }

    #[test]
    fn active_seat_is_protected_and_abandoned_seat_changes_keys() {
        let (mut f, old) = Fixture::playing();
        f.send(&old, 1, json!(["bauen"]));
        assert_eq!(f.join().unwrap_err().status, StatusCode::CONFLICT);
        f.pass(5);
        let new = f.join().unwrap().key;
        let request = json!({ "key": old, "seq": 0, "commands": [] }).to_string();
        assert_eq!(f.rejects(&request), StatusCode::UNAUTHORIZED);
        f.poll(HOST);
        let reply = f.poll(&new);
        assert_eq!(
            (&reply["status"], &reply["ack"]),
            (&json!("playing"), &json!(0))
        );
        assert_eq!(reply["state"]["commands"], json!([[1, "bauen"]]));
    }

    #[test]
    fn wrong_codes_are_throttled_per_device() {
        let mut f = Fixture::new();
        for _ in 0..MAX_FAILED_JOINS {
            let error = f.room.join("XXXXXX", PEER, f.now).unwrap_err();
            assert_eq!(error.status, StatusCode::FORBIDDEN);
        }
        assert_eq!(f.join().unwrap_err().status, StatusCode::TOO_MANY_REQUESTS);
        let other = "192.168.0.8".parse().unwrap();
        assert!(f.room.join(" abc-def ", other, f.now).is_ok());
        f.pass(60);
        assert!(f.join().is_ok());
    }

    #[test]
    fn malformed_requests_are_rejected() {
        let mut f = Fixture::new();
        let many = json!({ "key": HOST, "seq": 1, "commands": vec!["x"; MAX_COMMANDS + 1] });
        for request in [
            "",
            "[]",
            r#"{"key":"gastgeber","seq":-1,"commands":[]}"#,
            r#"{"key":"gastgeber","seq":0,"commands":["x"]}"#,
            r#"{"key":"gastgeber","seq":1,"commands":[]}"#,
            &many.to_string(),
        ] {
            assert_eq!(f.rejects(request), StatusCode::BAD_REQUEST, "{request}");
        }
        let huge = " ".repeat(MAX_REQUEST_BYTES + 1);
        assert_eq!(f.rejects(&huge), StatusCode::PAYLOAD_TOO_LARGE);
        let stranger = r#"{"key":"","seq":0,"commands":[]}"#;
        assert_eq!(f.rejects(stranger), StatusCode::UNAUTHORIZED);
    }
}
