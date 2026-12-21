//! Prüft den Gastgeber von außen: echte Engine, echte HTTP-Verbindungen.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread::sleep;
use std::time::Duration;

use auenwacht_lan::Host;
use serde_json::{Value, json};

struct Table {
    host: Host,
    address: String,
    code: String,
    host_key: String,
}

impl Table {
    fn open() -> Self {
        let host = Host::start().unwrap();
        let info: Value = serde_json::from_str(&host.info()).unwrap();
        let local = host.local_url();
        let (base, host_key) = local.split_once("/#host=").unwrap();
        assert_eq!(info["hostKey"], host_key);
        Self {
            address: base.strip_prefix("http://").unwrap().to_owned(),
            code: info["code"].as_str().unwrap().to_owned(),
            host_key: host_key.to_owned(),
            host,
        }
    }

    fn post(&self, path: &str, body: &Value) -> (u16, Value) {
        self.post_with(
            path,
            &body.to_string(),
            &[("content-type", "application/json")],
        )
    }

    fn post_with(&self, path: &str, body: &str, headers: &[(&str, &str)]) -> (u16, Value) {
        let mut request = agent().post(format!("http://{}{path}", self.address));
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        read(request.send(body).unwrap())
    }

    fn get(&self, path: &str) -> (u16, Value) {
        read(
            agent()
                .get(format!("http://{}{path}", self.address))
                .call()
                .unwrap(),
        )
    }

    fn join(&self) -> String {
        let (status, reply) = self.post("/api/join", &json!({ "code": self.code }));
        assert_eq!((status, &reply["side"]), (200, &json!(1)));
        reply["key"].as_str().unwrap().to_owned()
    }

    fn guest_frame(&self, key: &str, seq: u64, commands: Value) -> Value {
        let (status, reply) = self.post("/api/frame", &frame(key, seq, commands));
        assert_eq!(status, 200, "{reply}");
        reply
    }

    fn host_frame(&self) -> Value {
        let request = frame(&self.host_key, 0, json!([])).to_string();
        serde_json::from_str(&self.host.frame(&request).unwrap()).unwrap()
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(5)))
        .build()
        .into()
}

/// Antworten ohne JSON kommen als Text zurück.
fn read(mut response: ureq::http::Response<ureq::Body>) -> (u16, Value) {
    let text = response.body_mut().read_to_string().unwrap();
    let body = serde_json::from_str(&text).unwrap_or(Value::String(text));
    (response.status().as_u16(), body)
}

fn frame(key: &str, seq: u64, commands: Value) -> Value {
    json!({ "key": key, "seq": seq, "commands": commands })
}

#[test]
fn both_players_share_one_running_game() {
    let table = Table::open();
    assert_eq!(table.get("/api/room"), (200, json!({ "lan": true })));
    assert_eq!(table.host_frame()["status"], "waiting");

    let guest = table.join();
    let first = table.guest_frame(&guest, 0, json!([]));
    assert_eq!(
        (&first["status"], &first["side"]),
        (&json!("playing"), &json!(1))
    );
    assert!(first["state"].is_object());

    sleep(Duration::from_millis(500));
    let later = table.host_frame();
    assert_eq!(
        (&later["status"], &later["side"]),
        (&json!("playing"), &json!(0))
    );
    assert_ne!(later["state"], first["state"], "die Zeit steht still");
}

#[test]
fn host_key_works_over_http_too() {
    let table = Table::open();
    let reply = table.guest_frame(&table.host_key, 0, json!([]));
    assert_eq!(reply["side"], 0);
}

#[test]
fn commands_reach_the_engine_once() {
    let table = Table::open();
    let guest = table.join();
    table.host_frame();
    table.guest_frame(&guest, 0, json!([]));

    let surrender = json!([{ "type": "surrender" }]);
    let first = table.guest_frame(&guest, 1, surrender.clone());
    assert_eq!((&first["ack"], &first["errors"]), (&json!(1), &json!([])));
    let retry = table.guest_frame(&guest, 1, surrender);
    assert_eq!((&retry["ack"], &retry["errors"]), (&json!(1), &json!([])));

    let unknown = table.guest_frame(&guest, 2, json!([{ "type": "gibt-es-nicht" }]));
    assert_eq!(unknown["ack"], 2);
    assert_eq!(unknown["errors"].as_array().unwrap().len(), 1);
}

#[test]
fn silence_pauses_the_game_until_the_guest_returns() {
    let table = Table::open();
    let guest = table.join();
    table.host_frame();
    table.guest_frame(&guest, 0, json!([]));

    sleep(Duration::from_millis(5300));
    let paused = table.host_frame();
    assert_eq!(paused["status"], "paused");
    sleep(Duration::from_millis(300));
    assert_eq!(table.host_frame()["state"], paused["state"]);

    assert_eq!(table.guest_frame(&guest, 0, json!([]))["status"], "playing");
    sleep(Duration::from_millis(300));
    assert_ne!(table.host_frame()["state"], paused["state"]);
}

#[test]
fn strangers_cannot_join_or_command() {
    let table = Table::open();
    let (status, reply) = table.post("/api/join", &json!({ "code": "0000" }));
    assert_eq!(status, 403);
    assert!(reply["error"].as_str().unwrap().contains("Losung"));
    assert_eq!(table.post("/api/join", &json!({})).0, 400);
    let forged = frame("falsch", 1, json!([{ "type": "surrender" }]));
    assert_eq!(table.post("/api/frame", &forged).0, 401);
    assert!(table.host.frame(&forged.to_string()).is_err());

    table.join();
    assert_eq!(
        table.post("/api/join", &json!({ "code": table.code })).0,
        409
    );
}

#[test]
fn foreign_pages_and_oversized_bodies_are_refused() {
    let table = Table::open();
    let body = json!({ "code": table.code }).to_string();
    let json_type = ("content-type", "application/json");
    let own_origin = format!("http://{}", table.address);
    let status = |headers: &[(&str, &str)]| table.post_with("/api/join", &body, headers).0;

    assert_eq!(
        status(&[json_type, ("origin", "http://boese.example")]),
        403
    );
    assert_eq!(status(&[json_type, ("origin", "null")]), 403);
    assert_eq!(status(&[json_type, ("host", "boese.example")]), 403);
    assert_eq!(status(&[("content-type", "text/plain")]), 415);
    assert_eq!(status(&[json_type, ("origin", &own_origin)]), 200);

    let huge = "x".repeat(65 * 1024);
    let (status, reply) = table.post_with("/api/frame", &huge, &[json_type]);
    assert_eq!(status, 413);
    assert!(reply["error"].is_string());
}

#[test]
fn website_never_leaves_its_folder() {
    let table = Table::open();
    for path in [
        "/../Cargo.toml",
        "/..%2f..%2fCargo.toml",
        "/%2e%2e/Cargo.toml",
        "//etc/passwd",
        "/api/geheim",
    ] {
        assert_eq!(raw_status(&table.address, path), 404, "{path}");
    }
    let expected = if table.host.has_website() { 200 } else { 503 };
    assert_eq!(raw_status(&table.address, "/"), expected);
}

/// Schickt den Pfad unverändert, HTTP-Bibliotheken könnten `..` auflösen.
fn raw_status(address: &str, path: &str) -> u16 {
    let mut stream = TcpStream::connect(address).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).unwrap();
    String::from_utf8_lossy(&reply)[9..12].parse().unwrap()
}

#[test]
fn dropping_the_host_closes_everything() {
    fn assert_send_sync<T: Send + Sync>(_: &T) {}

    let table = Table::open();
    assert_send_sync(&table.host);
    let address = table.address.clone();
    let mut idle = TcpStream::connect(&address).unwrap();
    idle.write_all(b"POST /api/frame HTTP/1.1\r\n").unwrap();
    drop(table);
    assert!(TcpStream::connect(&address).is_err());
    idle.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    assert!(!matches!(idle.read(&mut [0; 16]), Ok(n) if n > 0));
}
