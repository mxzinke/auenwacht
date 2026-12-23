//! Der Datenkanal für Gäste auf der https-Seite des Spiels. Nach dem Vorbild
//! von libp2p „webrtc-direct“ kennt der Gastgeber keine Signalisierung: Er ist
//! ICE-lite, und der Gast baut die Antwort selbst aus dem Link. Darin stehen
//! Adressen, Port, der Fingerabdruck des Zertifikats und die Losung als ICE
//! `ufrag` und `pwd`. Nichts davon verlässt das Hausnetz.
//!
//! Eine neue Verbindung entsteht nur für eine STUN-Anfrage, die mit `pwd`
//! signiert ist. Im Kanal nennt der Gast `pwd` noch einmal, bevor er einen
//! Platz bekommt. Wer also die erste DTLS-Nachricht von fremder Adresse
//! vorwegnimmt, kommt trotzdem nicht ins Spiel.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::value::RawValue;
use str0m::channel::ChannelId;
use str0m::config::DtlsCert;
use str0m::crypto::Fingerprint;
use str0m::crypto::dtls::DtlsVersion;
use str0m::ice::StunMessage;
use str0m::net::{Protocol, Receive, Transmit};
use str0m::{Candidate, Event, IceConnectionState, IceCreds, Input, Output, Rtc, RtcConfig};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;

use crate::api::{self, Route};
use crate::error::ApiError;
use crate::room::{MAX_REQUEST_BYTES, Room};
use crate::{crypto, network, secret};

/// Name des einzigen Kanals, den der Gast öffnet.
pub const LABEL: &str = "auenwacht";
/// Größte Nachricht des Gastes: eine Anfrage und ihr Umschlag.
pub const MAX_MESSAGE: usize = MAX_REQUEST_BYTES + 1024;
/// Größere Antworten gehen in Stücken, damit kein Browser an seine Grenze
/// stößt. Die Proben stückeln schon den ersten Spielstand.
const PIECE: usize = if cfg!(test) { 4096 } else { 60 * 1024 };
const MAX_SESSIONS: usize = 12;
const MAX_PER_DEVICE: usize = 4;
/// Von der ersten STUN-Anfrage bis zum offenen Kanal.
const OPEN_LIMIT: Duration = Duration::from_secs(10);
/// Vom offenen Kanal bis zum Gruß.
const HELLO_LIMIT: Duration = Duration::from_secs(5);
/// Browser prüfen die Verbindung alle paar Sekunden mit STUN.
const SILENCE_LIMIT: Duration = Duration::from_secs(15);
/// Nach einer Absage, damit die Antwort noch hinausgeht.
const LINGER: Duration = Duration::from_secs(1);
/// Nachrichten je Sekunde und Vorrat. Ein Spieler fragt etwa 16-mal.
const QUESTIONS: (f64, f64) = (30.0, 60.0);
/// Pakete je Sekunde und Vorrat für ein Gerät. Ein Spieler schickt unter 100.
const DEVICE: (f64, f64) = (400.0, 800.0);
/// Dasselbe für alle Geräte zusammen und für Pakete ohne offene Verbindung.
const HOUSE: (f64, f64) = (3000.0, 4000.0);
const KNOCKS: (f64, f64) = (60.0, 120.0);
/// So viele Geräte zählt der Torwächter einzeln, alle weiteren gemeinsam.
const MAX_DEVICES: usize = 64;
/// Pakete am Stück, bevor die Verbindungen rechnen.
const BATCH: usize = 32;
/// So viele Adressen nimmt ein Link auf (`readTicket` in src/gate.ts).
const MAX_ADDRESSES: usize = 8;
/// Größtes UDP-Paket, das angenommen wird. WebRTC bleibt unter 1500 Byte.
const MAX_DATAGRAM: usize = 2048;

/// Offene UDP-Ports und die Zugangsdaten des Raums.
pub struct Gate {
    sockets: Vec<std::net::UdpSocket>,
    port: u16,
    ufrag: String,
    pwd: String,
    cert: DtlsCert,
    fingerprint: [u8; 32],
}

impl Gate {
    /// Bindet einen UDP-Port je Adresse, möglichst derselbe wie `port`. Ohne
    /// eine einzige Adresse gibt es keinen Datenkanal.
    pub fn open(ips: &[Ipv4Addr], port: u16) -> Result<Option<Self>, String> {
        let mut sockets = Vec::new();
        let mut chosen = port;
        for ip in ips.iter().filter(|ip| !ip.is_link_local()) {
            if sockets.len() == MAX_ADDRESSES {
                break;
            }
            let socket = std::net::UdpSocket::bind((*ip, chosen))
                .or_else(|e| {
                    if sockets.is_empty() {
                        std::net::UdpSocket::bind((*ip, 0))
                    } else {
                        Err(e)
                    }
                })
                .and_then(|s| s.set_nonblocking(true).map(|()| s));
            let Ok(socket) = socket else { continue };
            if let Ok(address) = socket.local_addr() {
                chosen = address.port();
                sockets.push(socket);
            }
        }
        if sockets.is_empty() {
            return Ok(None);
        }
        let (ufrag, pwd) = secret::new_ice()?;
        let (cert, fingerprint) = crypto::certificate()?;
        Ok(Some(Self {
            sockets,
            port: chosen,
            ufrag,
            pwd,
            cert,
            fingerprint,
        }))
    }

    /// Das Passwort, mit dem ein Gast im Kanal beitritt.
    pub fn password(&self) -> &str {
        &self.pwd
    }

    /// Der Teil des Links nach `#gast=`: `ip[,ip]:port:fingerabdruck:losung`.
    pub fn token(&self) -> String {
        let ips: Vec<String> = self
            .sockets
            .iter()
            .filter_map(|s| s.local_addr().ok())
            .map(|a| a.ip().to_string())
            .collect();
        format!(
            "{}:{}:{}:{}{}",
            ips.join(","),
            self.port,
            base64url(&self.fingerprint),
            self.ufrag,
            self.pwd
        )
    }

    /// Nimmt Verbindungen an, bis die Laufzeit endet.
    pub async fn run(self, room: Arc<Mutex<Room>>) {
        let (tx, mut rx) = mpsc::channel(512);
        let mut outs = Vec::new();
        for socket in self.sockets {
            let Ok(local) = socket.local_addr() else {
                continue;
            };
            let Ok(socket) = UdpSocket::from_std(socket) else {
                continue;
            };
            let socket = Arc::new(socket);
            tokio::spawn(listen(socket.clone(), local, tx.clone()));
            outs.push((local, socket));
        }
        drop(tx);
        let mut doors = Doors::new(self.ufrag, self.pwd, self.cert, &outs);
        loop {
            let wake = doors.drive(Instant::now(), &outs, &room);
            tokio::select! {
                datagram = rx.recv() => match datagram {
                    Some(datagram) => {
                        doors.receive(datagram);
                        for datagram in std::iter::from_fn(|| rx.try_recv().ok()).take(BATCH) {
                            doors.receive(datagram);
                        }
                    }
                    None => return,
                },
                () = tokio::time::sleep_until(wake.into()) => {}
            }
        }
    }
}

/// Ein Vorrat, der sich mit der Zeit wieder füllt.
struct Bucket {
    left: f64,
    filled: Instant,
}

impl Bucket {
    fn new(burst: f64, now: Instant) -> Self {
        Self {
            left: burst,
            filled: now,
        }
    }

    fn take(&mut self, (rate, burst): (f64, f64), now: Instant) -> bool {
        let seconds = now.saturating_duration_since(self.filled).as_secs_f64();
        self.left = (self.left + seconds * rate).min(burst);
        self.filled = now;
        let enough = self.left >= 1.0;
        if enough {
            self.left -= 1.0;
        }
        enough
    }
}

/// Zählt Pakete, bevor jemand sie liest. Wer das Haus überflutet, verliert
/// seine Pakete, und Uhr und Webseite laufen weiter.
struct Porter {
    house: Bucket,
    devices: HashMap<IpAddr, Bucket>,
    strangers: Bucket,
}

impl Porter {
    fn new(now: Instant) -> Self {
        Self {
            house: Bucket::new(HOUSE.1, now),
            devices: HashMap::new(),
            strangers: Bucket::new(DEVICE.1, now),
        }
    }

    fn admits(&mut self, peer: IpAddr, now: Instant) -> bool {
        if !self.devices.contains_key(&peer) && self.devices.len() >= MAX_DEVICES {
            self.devices
                .retain(|_, b| now.saturating_duration_since(b.filled) < SILENCE_LIMIT);
        }
        let device = if self.devices.contains_key(&peer) || self.devices.len() < MAX_DEVICES {
            self.devices
                .entry(peer)
                .or_insert_with(|| Bucket::new(DEVICE.1, now))
        } else {
            &mut self.strangers
        };
        device.take(DEVICE, now) && self.house.take(HOUSE, now)
    }
}

struct Datagram {
    local: SocketAddr,
    remote: SocketAddr,
    data: Vec<u8>,
    at: Instant,
}

/// Liest Pakete aus lokalen Netzen. Ist die Warteschlange voll, fällt das
/// Paket weg, wie jedes UDP-Paket wegfallen darf.
async fn listen(socket: Arc<UdpSocket>, local: SocketAddr, tx: mpsc::Sender<Datagram>) {
    let mut buf = vec![0; MAX_DATAGRAM + 1];
    let mut porter = Porter::new(Instant::now());
    loop {
        let (n, remote) = match socket.recv_from(&mut buf).await {
            Ok(got) => got,
            // Windows meldet hier auch verlorene Pakete an andere. Nicht im Kreis drehen.
            Err(_) => {
                tokio::time::sleep(Duration::from_millis(5)).await;
                continue;
            }
        };
        let near = matches!(remote.ip(), IpAddr::V4(ip) if network::is_local(ip));
        let now = Instant::now();
        if !near || n > MAX_DATAGRAM || !porter.admits(remote.ip(), now) {
            continue;
        }
        let datagram = Datagram {
            local,
            remote,
            data: buf[..n].to_vec(),
            at: now,
        };
        if tx.try_send(datagram).is_err() && tx.is_closed() {
            return;
        }
    }
}

/// Alle Verbindungen, je eine `Rtc` pro Gast.
struct Doors {
    config: RtcConfig,
    locals: Vec<SocketAddr>,
    ufrag: String,
    pwd: String,
    sessions: Vec<Session>,
    knocks: Bucket,
}

impl Doors {
    fn new(
        ufrag: String,
        pwd: String,
        cert: DtlsCert,
        outs: &[(SocketAddr, Arc<UdpSocket>)],
    ) -> Self {
        // The guest's certificate is unknown here. ICE and the password
        // inside the channel authenticate the guest instead.
        let config = RtcConfig::new()
            .set_crypto_provider(crypto::provider())
            .set_dtls_cert(cert)
            .set_dtls_version(DtlsVersion::Auto)
            .set_ice_lite(true)
            .set_fingerprint_verification(false)
            .set_local_ice_credentials(IceCreds {
                ufrag: ufrag.clone(),
                pass: pwd.clone(),
            })
            .set_sctp_max_message_size(MAX_MESSAGE as u32)
            .set_sctp_max_buffered_amount(1 << 20)
            .clear_codecs();
        Self {
            config,
            locals: outs.iter().map(|(local, _)| *local).collect(),
            ufrag,
            pwd,
            sessions: Vec::new(),
            knocks: Bucket::new(KNOCKS.1, Instant::now()),
        }
    }

    fn receive(&mut self, datagram: Datagram) {
        let Ok(contents) = Receive::new(
            Protocol::Udp,
            datagram.remote,
            datagram.local,
            &datagram.data,
        ) else {
            return;
        };
        let input = Input::Receive(datagram.at, contents);
        let known = self
            .sessions
            .iter()
            .position(|s| s.alive && guarded(|| s.rtc.accepts(&input)).unwrap_or(false));
        if let Some(i) = known {
            let session = &mut self.sessions[i];
            session.heard = datagram.at;
            session.feed(input);
            return;
        }
        if !self.knocks.take(KNOCKS, datagram.at) {
            return;
        }
        let Some(remote) = self.knock(&datagram.data) else {
            return;
        };
        let peer = datagram.remote.ip();
        let crowded = self.sessions.len() >= MAX_SESSIONS
            || self.sessions.iter().filter(|s| s.peer == peer).count() >= MAX_PER_DEVICE;
        if crowded {
            return;
        }
        if let Some(mut session) = self.welcome(remote, peer, datagram.at) {
            session.feed(input);
            self.sessions.push(session);
        }
    }

    /// Der `ufrag` des Gastes, falls die Anfrage an diesen Raum ging und mit
    /// dessen Passwort signiert ist.
    fn knock(&self, data: &[u8]) -> Option<String> {
        let message = StunMessage::parse(data).ok()?;
        if !message.is_binding_request() {
            return None;
        }
        let (local, remote) = message.split_username()?;
        let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'+' || b == b'/';
        if !secret::same(local, &self.ufrag)
            || !(4..=64).contains(&remote.len())
            || !remote.bytes().all(plain)
        {
            return None;
        }
        let remote = remote.to_owned();
        message
            .verify(self.pwd.as_bytes(), crypto::sha1_hmac)
            .then_some(remote)
    }

    fn welcome(&self, remote: String, peer: IpAddr, now: Instant) -> Option<Session> {
        let config = self.config.clone();
        let locals = self.locals.clone();
        let rtc = guarded(move || -> Option<Rtc> {
            let mut rtc = config.build(now);
            for local in locals {
                rtc.add_local_candidate(Candidate::host(local, "udp").ok()?);
            }
            let mut api = rtc.direct_api();
            // Lite agents only answer, so the guest's password is never used.
            api.set_remote_ice_credentials(IceCreds {
                ufrag: remote,
                pass: String::new(),
            });
            api.set_ice_controlling(false);
            // str0m wants something to compare with, even when it does not compare.
            api.set_remote_fingerprint(Fingerprint {
                hash_func: "sha-256".into(),
                bytes: vec![0; 32],
            });
            api.start_dtls(false).ok()?;
            api.start_sctp(false);
            Some(rtc)
        })??;
        Some(Session {
            rtc,
            peer,
            born: now,
            heard: now,
            channel: None,
            stage: Stage::Opening,
            questions: Bucket::new(QUESTIONS.1, now),
            alive: true,
        })
    }

    /// Verarbeitet, was die Verbindungen senden wollen und was abgelaufen ist.
    /// Gibt den nächsten Zeitpunkt zurück, zu dem es wieder etwas zu tun gibt.
    fn drive(
        &mut self,
        now: Instant,
        outs: &[(SocketAddr, Arc<UdpSocket>)],
        room: &Mutex<Room>,
    ) -> Instant {
        let mut wake = now + Duration::from_secs(1);
        for session in &mut self.sessions {
            session.feed(Input::Timeout(now));
            while session.alive {
                match guarded(|| session.rtc.poll_output()) {
                    Some(Ok(Output::Timeout(at))) => {
                        wake = wake.min(at);
                        break;
                    }
                    Some(Ok(Output::Transmit(transmit))) => send(outs, &transmit),
                    Some(Ok(Output::Event(event))) => session.event(event, now, room),
                    _ => session.alive = false,
                }
            }
            session.expire(now);
        }
        self.sessions.retain_mut(|session| {
            if !session.alive {
                session.rtc.disconnect();
            }
            session.alive
        });
        wake.max(now + Duration::from_millis(1))
    }
}

fn send(outs: &[(SocketAddr, Arc<UdpSocket>)], transmit: &Transmit) {
    let socket = outs
        .iter()
        .find(|(local, _)| *local == transmit.source)
        .or(outs.first());
    if let Some((_, socket)) = socket {
        let _ = socket.try_send_to(&transmit.contents, transmit.destination);
    }
}

/// A panic in the WebRTC stack ends one connection, not the host.
fn guarded<T>(action: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(action)).ok()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// ICE, DTLS und SCTP laufen noch.
    Opening,
    /// Der Kanal ist offen, der Gruß fehlt.
    Greeting(Instant),
    /// Ausgaben passen, Anfragen gehen an die Sitzung.
    Ready,
    /// Abgewiesen. Die letzte Antwort geht noch hinaus.
    Refused(Instant),
}

struct Session {
    rtc: Rtc,
    peer: IpAddr,
    born: Instant,
    heard: Instant,
    channel: Option<ChannelId>,
    stage: Stage,
    questions: Bucket,
    alive: bool,
}

#[derive(Deserialize)]
struct Envelope<'a> {
    id: u32,
    op: String,
    #[serde(borrow)]
    body: &'a RawValue,
}

impl Session {
    fn feed(&mut self, input: Input) {
        if !matches!(guarded(|| self.rtc.handle_input(input)), Some(Ok(()))) {
            self.alive = false;
        }
    }

    fn event(&mut self, event: Event, now: Instant, room: &Mutex<Room>) {
        match event {
            Event::ChannelOpen(id, label) => {
                if self.channel.is_none() && label == LABEL {
                    self.channel = Some(id);
                    self.stage = Stage::Greeting(now);
                } else {
                    self.rtc.direct_api().close_data_channel(id);
                }
            }
            Event::ChannelData(data) if Some(data.id) == self.channel => {
                self.message(data.binary, &data.data, now, room);
            }
            Event::ChannelClose(id) if Some(id) == self.channel => self.alive = false,
            Event::IceConnectionStateChange(IceConnectionState::Disconnected) => self.alive = false,
            _ => {}
        }
    }

    /// Eine Anfrage `{"id","op","body"}`. Die Antwort trägt dieselbe `id` und
    /// entweder `ok` mit dem JSON wie über HTTP oder `error` und `status`.
    fn message(&mut self, binary: bool, data: &[u8], now: Instant, room: &Mutex<Room>) {
        let patient = self.questions.take(QUESTIONS, now);
        let text = std::str::from_utf8(data).ok();
        let envelope = text.and_then(|t| serde_json::from_str::<Envelope>(t).ok());
        let (Some(envelope), false, true) = (envelope, binary, patient) else {
            self.alive = false;
            return;
        };
        let refuse = |stage: &mut Stage, message: &str| {
            *stage = Stage::Refused(now);
            Err(ApiError::new(StatusCode::PRECONDITION_REQUIRED, message))
        };
        let reply = match (self.stage, envelope.op.as_str()) {
            (Stage::Greeting(_), "hello") => api::greet(envelope.body.get()).map(|(reply, ok)| {
                self.stage = if ok {
                    Stage::Ready
                } else {
                    Stage::Refused(now)
                };
                reply
            }),
            (Stage::Ready, op) => match Route::named(op) {
                Some(route @ (Route::Join | Route::Frame)) => {
                    api::answer(room, route, envelope.body.get(), self.peer, now)
                }
                _ => Err(ApiError::new(
                    StatusCode::NOT_FOUND,
                    "Dieser Weg ist unbekannt.",
                )),
            },
            (Stage::Refused(_), _) => return,
            _ => refuse(&mut self.stage, "Erst der Gruß, dann der Brief."),
        };
        let id = envelope.id;
        let text = match reply {
            Ok(ok) => format!("{{\"id\":{id},\"ok\":{ok}}}"),
            Err(error) => serde_json::json!({
                "id": id,
                "error": error.message,
                "status": error.status.as_u16(),
            })
            .to_string(),
        };
        self.send(id, &text);
    }

    /// Lange Antworten gehen als `+id stück anzahl`, Zeilenumbruch, Text.
    fn send(&mut self, id: u32, text: &str) {
        let Some(channel) = self.channel else { return };
        let mut pieces = Vec::new();
        if text.len() <= PIECE {
            pieces.push(text.to_owned());
        } else {
            let mut rest = text;
            let mut parts = Vec::new();
            while !rest.is_empty() {
                let mut end = rest.len().min(PIECE);
                while !rest.is_char_boundary(end) {
                    end -= 1;
                }
                parts.push(&rest[..end]);
                rest = &rest[end..];
            }
            let count = parts.len();
            for (i, part) in parts.into_iter().enumerate() {
                pieces.push(format!("+{id} {i} {count}\n{part}"));
            }
        }
        for piece in pieces {
            let written = guarded(|| {
                self.rtc
                    .channel(channel)
                    .map(|mut c| c.write(false, piece.as_bytes()))
            });
            // A guest that stops reading fills the buffer. It reconnects anyway.
            if !matches!(written, Some(Some(Ok(true)))) {
                self.alive = false;
                return;
            }
        }
    }

    fn expire(&mut self, now: Instant) {
        let since = |t: Instant| now.saturating_duration_since(t);
        let late = match self.stage {
            Stage::Opening => since(self.born) > OPEN_LIMIT,
            Stage::Greeting(t) => since(t) > HELLO_LIMIT,
            Stage::Refused(t) => since(t) > LINGER,
            Stage::Ready => false,
        };
        if late || since(self.heard) > SILENCE_LIMIT || !self.rtc.is_alive() {
            self.alive = false;
        }
    }
}

/// Base64 ohne Polsterung, mit `-` und `_`: 43 Zeichen für den Fingerabdruck.
fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
        }
    }
    out
}

#[cfg(test)]
mod tests;
