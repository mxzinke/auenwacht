//! Spielregeln der Sitzung: Plätze, Anmeldung, Pausen und Befehlspakete. Kennt
//! weder HTTP noch die Systemzeit, jede Methode bekommt den Zeitpunkt übergeben.

use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::value::RawValue;

use crate::delta::delta;
use crate::error::ApiError;
use crate::secret;

/// Plätze einer Partie. Für größere Partien reichen dieser Wert und eine
/// Simulation, die ebenso viele Seiten kennt.
const SEATS: usize = 2;
/// So lange darf ein Spieler schweigen, bevor die Partie pausiert.
const ABSENCE_LIMIT: Duration = Duration::from_secs(5);
/// Auf Wunsch des wartenden Spielers nach zwei Minuten werten.
const CLAIM_DELAY: Duration = Duration::from_secs(120);
/// Größte Anfrage in Bytes, gültig für HTTP und den lokalen Aufruf.
pub const MAX_REQUEST_BYTES: usize = 64 * 1024;
const MAX_COMMANDS: usize = 256;
const MAX_FAILED_JOINS: u32 = 10;
const FAILED_JOIN_WINDOW: Duration = Duration::from_secs(60);

/// Was die Sitzung von der Spiel-Engine braucht.
pub trait Simulation: Send {
    fn step(&mut self);
    fn win_by_absence(&mut self, side: usize) -> Result<(), String>;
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
            .map_err(|_| "Diesen Befehl kennt die Wache nicht.".to_owned())?;
        auenwacht_engine::Game::command(self, side, command)
    }

    fn win_by_absence(&mut self, side: usize) -> Result<(), String> {
        auenwacht_engine::Game::win_by_absence(self, side)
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
    /// Der Stand, den der Spieler schon hat. Ohne ihn kommt der ganze.
    have: Option<u64>,
}

#[derive(Serialize)]
struct FrameReply<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<&'a RawValue>,
    /// Was sich seit `have` geändert hat, leer ohne Änderung.
    #[serde(skip_serializing_if = "Option::is_none")]
    patch: Option<Value>,
    version: u64,
    side: usize,
    status: Status,
    ack: u64,
    claim_in: Option<u64>,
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
    present_since: Instant,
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
            present_since: now,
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

/// Der letzte Spielstand als Text und die Stände der letzten Sekunden, gegen
/// die sich ein Unterschied bilden lässt.
struct Ledger {
    stale: bool,
    text: Box<RawValue>,
    versions: VecDeque<(u64, Value)>,
}

/// So viele Stände bleiben liegen. Bei zehn Ticks je Sekunde drei Sekunden.
const KEPT: usize = 30;

impl Ledger {
    fn new() -> Self {
        Self {
            stale: true,
            text: RawValue::NULL.to_owned(),
            versions: VecDeque::new(),
        }
    }

    fn refresh(&mut self, game: &dyn Simulation) -> serde_json::Result<()> {
        if !self.stale {
            return Ok(());
        }
        let text = RawValue::from_string(game.snapshot())?;
        self.stale = false;
        if !self.versions.is_empty() && text.get() == self.text.get() {
            return Ok(());
        }
        let next = self.versions.back().map_or(1, |(version, _)| version + 1);
        self.versions
            .push_back((next, serde_json::from_str(text.get())?));
        self.text = text;
        if self.versions.len() > KEPT {
            self.versions.pop_front();
        }
        Ok(())
    }

    fn since(&self, have: u64) -> Option<Option<Value>> {
        let (_, newest) = self.versions.back()?;
        let (_, old) = self.versions.iter().find(|(version, _)| *version == have)?;
        Some(delta(old, newest))
    }
}

pub struct Room {
    game: Box<dyn Simulation>,
    ledger: Ledger,
    code: String,
    /// The long password from the guest's link, and that link. The data
    /// channel joins with it, a typed address trades the code for the link.
    ticket: Option<(String, String)>,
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
            ledger: Ledger::new(),
            code,
            ticket: None,
            seats,
            started: false,
            failed_joins: HashMap::new(),
        }
    }

    /// Öffnet den Weg über die https-Seite: `ticket` gilt dann wie die Losung.
    pub fn admit(&mut self, ticket: String, link: String) {
        self.ticket = Some((ticket, link));
    }

    /// Tauscht die getippte Losung gegen den Link zur https-Seite. Zählt
    /// Fehlversuche wie der Beitritt.
    pub fn invite(&mut self, code: &str, peer: IpAddr, now: Instant) -> Result<String, ApiError> {
        self.check_code(code, peer, now)?;
        self.ticket
            .as_ref()
            .map(|(_, link)| link.clone())
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::NOT_FOUND,
                    "Der Bote findet keinen Weg. Prüft den Zugang daheim.",
                )
            })
    }

    /// Rechnet einen Tick weiter, sofern alle Spieler da sind.
    pub fn tick(&mut self, now: Instant) {
        if self.status(now) == Status::Playing {
            self.game.step();
            self.ledger.stale = true;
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
                    "Rotenfels hat bereits einen Herrn. Versucht es in wenigen Augenblicken erneut.",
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
                    "Euer Geleitbrief ist verfallen. Nennt Eure Losung aufs Neue.",
                )
            })?;
        let seat = self.seats[side]
            .as_mut()
            .expect("Platz wurde eben gefunden");
        if !seat.loaded || !seat.in_contact(now) {
            seat.present_since = now;
        }
        seat.last_contact = now;
        seat.loaded = true;
        self.started |= self.everyone_present(now);
        let status = self.status(now);
        // Both might have gone offline. A returning player cannot claim an
        // earlier period during which neither player was waiting in the room.
        let claim_in = if status == Status::Paused {
            self.seats[1 - side].as_ref().map(|other| {
                let since = other
                    .last_contact
                    .max(self.seats[side].as_ref().unwrap().present_since);
                CLAIM_DELAY
                    .as_secs()
                    .saturating_sub(now.saturating_duration_since(since).as_secs())
            })
        } else {
            None
        };

        let seat = self.seats[side]
            .as_mut()
            .expect("Platz wurde eben gefunden");
        let gap;
        let errors: &[String] = if request.seq == 0 || request.seq < seat.ack {
            &[]
        } else if request.seq == seat.ack {
            &seat.errors
        } else if request.seq == seat.ack + 1 {
            seat.errors = run_commands(&mut *self.game, side, status, claim_in, request.commands);
            self.ledger.stale = true;
            seat.ack = request.seq;
            &seat.errors
        } else {
            gap = [format!(
                "Brief {} kam außer der Reihe. Es fehlt Brief {}.",
                request.seq,
                seat.ack + 1
            )];
            &gap
        };

        self.ledger.refresh(&*self.game).map_err(internal)?;
        let change = request.have.and_then(|have| self.ledger.since(have));
        serde_json::to_string(&FrameReply {
            state: change.is_none().then_some(&*self.ledger.text),
            patch: change.flatten(),
            version: self
                .ledger
                .versions
                .back()
                .map_or(0, |(version, _)| *version),
            side,
            status,
            ack: seat.ack,
            claim_in,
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
                "Zu oft die falsche Losung. Wartet eine Minute.",
            ));
        }
        let ticket = self.ticket.as_ref().map(|(ticket, _)| ticket.as_str());
        let fits = secret::same(&secret::normalize_code(code), &self.code)
            || ticket.is_some_and(|ticket| secret::same(code, ticket));
        if !fits {
            let failed = self.failed_joins.entry(peer).or_insert(FailedJoins {
                count: 0,
                since: now,
            });
            failed.count += 1;
            return Err(ApiError::new(
                StatusCode::FORBIDDEN,
                "Die Losung stimmt nicht. Fragt Euren Gastgeber nach dem Wort im Brief.",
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
            "Der Brief ist zu lang.",
        ));
    }
    let bad_request = |message: &str| ApiError::new(StatusCode::BAD_REQUEST, message);
    let request: FrameRequest =
        serde_json::from_str(request).map_err(|_| bad_request("Die Schrift ist unleserlich."))?;
    if request.commands.len() > MAX_COMMANDS {
        return Err(bad_request("Zu viele Befehle in einem Brief."));
    }
    if (request.seq == 0) != request.commands.is_empty() {
        return Err(bad_request("Der Bote hat die Briefe vertauscht."));
    }
    Ok(request)
}

fn run_commands(
    game: &mut dyn Simulation,
    side: usize,
    status: Status,
    claim_in: Option<u64>,
    commands: Vec<Value>,
) -> Vec<String> {
    if status == Status::Waiting {
        return vec!["Der Streit beginnt, sobald beide Burgherren zugegen sind.".to_owned()];
    }
    commands
        .into_iter()
        .filter_map(|command| {
            if command == serde_json::json!({"type":"claim"}) {
                return if status == Status::Paused && claim_in == Some(0) {
                    game.win_by_absence(side).err()
                } else {
                    Some(
                        "Die Gegenburg hat geantwortet oder die Frist ist noch nicht verstrichen."
                            .into(),
                    )
                };
            }
            if status == Status::Paused && command != serde_json::json!({"type":"surrender"}) {
                return Some("Die Waffen ruhen, bis beide Burgherren zurück sind.".into());
            }
            game.command(side, command).err()
        })
        .collect()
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

        fn win_by_absence(&mut self, side: usize) -> Result<(), String> {
            self.command(side, json!("absence"))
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
    fn a_known_state_is_answered_with_its_changes() {
        use crate::delta::apply;
        let (mut f, guest) = Fixture::playing();
        let ask = |f: &mut Fixture, have: Value| -> Value {
            let request = json!({ "key": guest, "seq": 0, "commands": [], "have": have });
            serde_json::from_str(&f.room.frame(&request.to_string(), f.now).unwrap()).unwrap()
        };
        let first = ask(&mut f, Value::Null);
        let same = ask(&mut f, first["version"].clone());
        assert_eq!(same["version"], first["version"]);
        assert!(same.get("state").is_none() && same.get("patch").is_none());

        f.room.tick(f.now);
        f.send(HOST, 1, json!(["bauen"]));
        let later = ask(&mut f, first["version"].clone());
        assert!(later.get("state").is_none());
        let whole = ask(&mut f, Value::Null);
        assert_eq!(apply(&first["state"], &later["patch"]), whole["state"]);

        // Wer zu lange geschwiegen hat, bekommt wieder alles.
        for _ in 0..KEPT + 1 {
            f.room.tick(f.now);
            f.poll(HOST);
        }
        assert!(ask(&mut f, first["version"].clone())["state"].is_object());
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
    fn only_a_continuously_present_player_can_claim_after_two_minutes() {
        for guest_waits in [false, true] {
            let (mut f, g) = Fixture::playing();
            let (waiting, absent) = if guest_waits {
                (g.as_str(), HOST)
            } else {
                (HOST, g.as_str())
            };
            let claim = json!([{"type":"claim"}]);
            assert_eq!(
                f.send(waiting, 1, claim.clone())["errors"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            f.pass(240);
            assert_eq!(f.poll(waiting)["claim_in"], 120);
            for _ in 0..39 {
                f.pass(3);
                f.poll(waiting);
            }
            assert_eq!(f.send(waiting, 2, claim.clone())["claim_in"], 3);
            f.pass(3);
            let accepted = f.send(waiting, 3, claim.clone());
            assert_eq!(accepted["claim_in"], 0);
            assert_eq!(
                accepted["state"]["commands"],
                json!([[usize::from(guest_waits), "absence"]])
            );
            assert_eq!(f.send(waiting, 3, claim.clone()), accepted);
            f.poll(absent);
            assert!(f.send(waiting, 4, claim)["claim_in"].is_null());
        }
    }

    #[test]
    fn reconnection_cancels_the_claim_but_a_waiting_player_can_concede() {
        let (mut f, g) = Fixture::playing();
        for _ in 0..40 {
            f.pass(3);
            f.poll(HOST);
        }
        assert_eq!(f.poll(HOST)["claim_in"], 0);
        f.poll(&g);
        let refused = f.send(HOST, 1, json!([{"type":"claim"}]));
        assert_eq!(refused["state"]["commands"], json!([]));
        assert_eq!(refused["errors"].as_array().unwrap().len(), 1);
        f.pass(6);
        let reply = f.send(&g, 1, json!([{"type":"surrender"}]));
        assert_eq!(
            reply["state"]["commands"],
            json!([[1,{"type":"surrender"}]])
        );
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
    fn the_link_password_joins_and_a_typed_code_fetches_the_link() {
        let mut f = Fixture::new();
        let missing = f.room.invite("ABCDEF", PEER, f.now).unwrap_err();
        assert_eq!(missing.status, StatusCode::NOT_FOUND);
        f.room
            .admit("geheimeslosungswort".into(), "https://x/#gast=1".into());
        assert_eq!(
            f.room.invite(" abc-def", PEER, f.now).unwrap(),
            "https://x/#gast=1"
        );
        let wrong = f.room.invite("XXXXXX", PEER, f.now).unwrap_err();
        assert_eq!(wrong.status, StatusCode::FORBIDDEN);
        let shouted = f.room.join("GEHEIMESLOSUNGSWORT", PEER, f.now).unwrap_err();
        assert_eq!(shouted.status, StatusCode::FORBIDDEN);
        assert_eq!(
            f.room
                .join("geheimeslosungswort", PEER, f.now)
                .unwrap()
                .side,
            1
        );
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
