//! Der Datenkanal von außen: ein Gast mit eigenem str0m, echte UDP-Pakete
//! über 127.0.0.1 und die echte Engine.

use std::collections::{HashMap, VecDeque};
use std::net::UdpSocket as Socket;
use std::thread::JoinHandle;

use serde_json::{Value, json};
use str0m::channel::ChannelConfig;

use super::*;

const HOST_KEY: &str = "0123456789abcdef0123456789abcdef";

/// Ein Raum mit Pforte auf 127.0.0.1, die bis zum Ende des Tests läuft.
struct Table {
    address: SocketAddr,
    ufrag: String,
    pwd: String,
    fingerprint: [u8; 32],
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Table {
    fn open() -> Self {
        let game = auenwacht_engine::Game::duel_with(auenwacht_engine::Landscape::Forst, 0, false);
        let mut room = Room::new(
            Box::new(game),
            "ABCDEF".into(),
            HOST_KEY.into(),
            Instant::now(),
        );
        let gate = Gate::open(&[Ipv4Addr::LOCALHOST], 0).unwrap().unwrap();
        let token = gate.token();
        room.admit(
            gate.password().to_owned(),
            format!("https://x/#gast={token}"),
        );
        let parts: Vec<&str> = token.split(':').collect();
        let [ip, port, print, losung] = parts[..] else {
            panic!("{token}")
        };
        assert_eq!(ip, "127.0.0.1");
        assert_eq!((print.len(), losung.len()), (43, 32));
        let room = Arc::new(Mutex::new(room));
        let (stop, stopped) = tokio::sync::oneshot::channel();
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async {
                tokio::select! {
                    _ = stopped => {}
                    () = gate.run(room) => {}
                }
            });
        });
        Self {
            address: format!("{ip}:{port}").parse().unwrap(),
            ufrag: losung[..8].to_owned(),
            pwd: losung[8..].to_owned(),
            fingerprint: decode(print),
            stop: Some(stop),
            thread: Some(thread),
        }
    }

    fn guest(&self) -> Guest {
        Guest::new(self.address, &self.ufrag, &self.pwd, self.fingerprint)
    }

    /// Ein Gast, der gegrüßt hat und bereit ist.
    fn greeted(&self) -> Guest {
        let mut guest = self.guest();
        assert!(guest.open(Duration::from_secs(5)), "Kanal öffnet nicht");
        let hello = guest.ask("hello", hello(api::edition())).unwrap();
        assert_eq!(hello["ok"]["accepted"], true, "{hello}");
        guest
    }
}

impl Drop for Table {
    fn drop(&mut self) {
        let _ = self.stop.take().unwrap().send(());
        let _ = self.thread.take().unwrap().join();
    }
}

fn hello(edition: &str) -> Value {
    json!({ "protocol": api::PROTOCOL, "edition": edition })
}

fn decode(text: &str) -> [u8; 32] {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'-' => 62,
        _ => 63,
    };
    let mut bits = 0u32;
    let mut count = 0;
    let mut out = Vec::new();
    for c in text.bytes() {
        bits = bits << 6 | u32::from(value(c));
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    out.try_into().unwrap()
}

/// Spielt den Browser: volles ICE, DTLS-Client mit festem Fingerabdruck,
/// ein Kanal.
struct Guest {
    rtc: Rtc,
    socket: Socket,
    local: SocketAddr,
    channel: ChannelId,
    open: bool,
    closed: bool,
    inbox: VecDeque<String>,
    pieces: HashMap<u32, Vec<String>>,
    next: u32,
}

impl Guest {
    fn new(gate: SocketAddr, ufrag: &str, pwd: &str, fingerprint: [u8; 32]) -> Self {
        let socket = Socket::bind("127.0.0.1:0").unwrap();
        let local = socket.local_addr().unwrap();
        let (cert, _) = crypto::certificate().unwrap();
        let mut rtc = RtcConfig::new()
            .set_crypto_provider(crypto::provider())
            .set_dtls_cert(cert)
            .clear_codecs()
            .build(Instant::now());
        rtc.add_local_candidate(Candidate::host(local, "udp").unwrap());
        rtc.add_remote_candidate(Candidate::host(gate, "udp").unwrap());
        let mut api = rtc.direct_api();
        // Like a browser, every connection has its own ufrag.
        let (ufrag_own, pass) = secret::new_ice().unwrap();
        api.set_local_ice_credentials(IceCreds {
            ufrag: ufrag_own,
            pass,
        });
        api.set_remote_ice_credentials(IceCreds {
            ufrag: ufrag.into(),
            pass: pwd.into(),
        });
        api.set_ice_controlling(true);
        api.set_remote_fingerprint(Fingerprint {
            hash_func: "sha-256".into(),
            bytes: fingerprint.to_vec(),
        });
        api.start_dtls(true).unwrap();
        api.start_sctp(true);
        let channel = api.create_data_channel(ChannelConfig {
            label: LABEL.into(),
            ..Default::default()
        });
        Self {
            rtc,
            socket,
            local,
            channel,
            open: false,
            closed: false,
            inbox: VecDeque::new(),
            pieces: HashMap::new(),
            next: 1,
        }
    }

    /// Lässt die Verbindung `wait` lang arbeiten oder bis `done` gilt.
    fn pump(&mut self, wait: Duration, done: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + wait;
        let mut buf = vec![0; 2048];
        while !done(self) && !self.closed {
            let timeout = loop {
                match self.rtc.poll_output() {
                    Ok(Output::Timeout(at)) => break at,
                    Ok(Output::Transmit(t)) => {
                        let _ = self.socket.send_to(&t.contents, t.destination);
                    }
                    Ok(Output::Event(event)) => self.event(event),
                    Err(_) => {
                        self.closed = true;
                        return;
                    }
                }
            };
            let now = Instant::now();
            if now >= deadline {
                return;
            }
            let until = timeout.min(deadline).max(now + Duration::from_millis(1));
            self.socket.set_read_timeout(Some(until - now)).unwrap();
            let input = match self.socket.recv_from(&mut buf) {
                Ok((n, from)) => match Receive::new(Protocol::Udp, from, self.local, &buf[..n]) {
                    Ok(r) => Input::Receive(Instant::now(), r),
                    Err(_) => continue,
                },
                Err(_) => Input::Timeout(Instant::now()),
            };
            if self.rtc.handle_input(input).is_err() {
                self.closed = true;
            }
        }
    }

    fn event(&mut self, event: Event) {
        match event {
            Event::ChannelOpen(..) => self.open = true,
            Event::ChannelClose(_) => self.closed = true,
            Event::ChannelData(data) => {
                let text = String::from_utf8(data.data).unwrap();
                let Some(piece) = text.strip_prefix('+') else {
                    self.inbox.push_back(text);
                    return;
                };
                let (head, part) = piece.split_once('\n').unwrap();
                let head: Vec<u32> = head.split(' ').map(|n| n.parse().unwrap()).collect();
                let list = self.pieces.entry(head[0]).or_default();
                list.push(part.to_owned());
                if list.len() == head[2] as usize {
                    let whole = self.pieces.remove(&head[0]).unwrap().concat();
                    self.inbox.push_back(whole);
                }
            }
            _ => {}
        }
    }

    fn open(&mut self, wait: Duration) -> bool {
        self.pump(wait, |g| g.open);
        self.open
    }

    fn write(&mut self, binary: bool, data: &[u8]) {
        let mut channel = self.rtc.channel(self.channel).expect("Kanal fehlt");
        assert!(channel.write(binary, data).unwrap());
    }

    fn ask(&mut self, op: &str, body: Value) -> Option<Value> {
        let id = self.next;
        self.next += 1;
        let text = json!({ "id": id, "op": op, "body": body }).to_string();
        self.write(false, text.as_bytes());
        self.pump(Duration::from_secs(3), |g| !g.inbox.is_empty());
        let reply: Value = serde_json::from_str(&self.inbox.pop_front()?).unwrap();
        assert_eq!(reply["id"], id);
        Some(reply)
    }

    fn frame(&mut self, key: &str) -> Value {
        let reply = self
            .ask("frame", json!({ "key": key, "seq": 0, "commands": [] }))
            .expect("keine Antwort");
        reply["ok"].clone()
    }
}

#[test]
fn a_guest_greets_joins_and_plays() {
    let table = Table::open();
    let mut guest = table.greeted();
    let joined = guest.ask("join", json!({ "code": table.pwd })).unwrap();
    assert_eq!(joined["ok"]["side"], 1, "{joined}");
    let key = joined["ok"]["key"].as_str().unwrap().to_owned();
    let frame = guest.frame(&key);
    assert_eq!(frame["side"], 1);
    assert!(frame["state"]["squads"].is_array());
    // The full state is larger than one piece and arrives whole.
    assert!(frame.to_string().len() > 1000);
    let later = guest.ask(
        "frame",
        json!({ "key": key, "seq": 0, "commands": [], "have": frame["version"] }),
    );
    assert!(later.unwrap()["ok"].get("state").is_none());

    // The host's own seat over the data channel, as the standalone host offers it.
    let mut host = table.greeted();
    assert_eq!(host.frame(HOST_KEY)["side"], 0);
    assert_eq!(host.frame(HOST_KEY)["status"], "playing");
}

#[test]
fn errors_answer_like_http() {
    let table = Table::open();
    let mut guest = table.greeted();
    let wrong = guest.ask("join", json!({ "code": "falsch" })).unwrap();
    assert_eq!(wrong["status"], 403);
    assert!(wrong["error"].as_str().unwrap().contains("Losung"));
    let stranger = guest.ask("frame", json!({ "key": "x", "seq": 0, "commands": [] }));
    assert_eq!(stranger.unwrap()["status"], 401);
    let unknown = guest.ask("invite", json!({ "code": "ABCDEF" })).unwrap();
    assert_eq!(unknown["status"], 404);
    // The short code works too, the seat is free.
    let joined = guest.ask("join", json!({ "code": "abc-def" })).unwrap();
    assert_eq!(joined["ok"]["side"], 1);
}

#[test]
fn a_wrong_password_gets_no_answer() {
    let table = Table::open();
    let mut guest = Guest::new(
        table.address,
        &table.ufrag,
        "falschfalschfalschfalsch",
        table.fingerprint,
    );
    assert!(!guest.open(Duration::from_secs(3)));
    let mut stranger = Guest::new(table.address, "andersal", &table.pwd, table.fingerprint);
    assert!(!stranger.open(Duration::from_secs(1)));
    table.greeted();
}

#[test]
fn a_wrong_fingerprint_never_opens() {
    let table = Table::open();
    let mut print = table.fingerprint;
    print[0] ^= 1;
    let mut guest = Guest::new(table.address, &table.ufrag, &table.pwd, print);
    assert!(!guest.open(Duration::from_secs(3)));
    table.greeted();
}

#[test]
fn other_editions_are_refused_before_a_seat() {
    let table = Table::open();
    let mut guest = table.guest();
    assert!(guest.open(Duration::from_secs(5)));
    let hello = guest.ask("hello", hello("0.0.1")).unwrap();
    assert_eq!(hello["ok"]["accepted"], false);
    assert_eq!(hello["ok"]["edition"], api::edition());
    assert!(guest.ask("join", json!({ "code": table.pwd })).is_none());
    // The seat is still free for a guest with the right edition.
    let mut other = table.greeted();
    let joined = other.ask("join", json!({ "code": table.pwd })).unwrap();
    assert_eq!(joined["ok"]["side"], 1);

    let mut hasty = table.guest();
    assert!(hasty.open(Duration::from_secs(5)));
    let early = hasty.ask("join", json!({ "code": table.pwd })).unwrap();
    assert_eq!(early["status"], 428);
}

#[test]
fn garbage_does_not_stop_the_gate() {
    let table = Table::open();
    let noise = Socket::bind("127.0.0.1:0").unwrap();
    let mut seed = 7u32;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    // STUN header with our cookie, but cut short or signed with nonsense.
    let mut stun = vec![0x00, 0x01, 0x00, 0x20, 0x21, 0x12, 0xa4, 0x42];
    stun.extend([7; 12]);
    stun.extend([0x00, 0x06, 0x00, 0x11]);
    stun.extend(format!("{}:abcd", table.ufrag).bytes());
    stun.extend([0; 3]);
    stun.extend([0x00, 0x08, 0x00, 0x14]);
    stun.extend([1; 20]);
    for round in 0..3000 {
        let len = (random() % 1600) as usize;
        let mut packet: Vec<u8> = (0..len).map(|_| random() as u8).collect();
        match round % 5 {
            0 => packet.clone_from(&stun),
            1 => packet = stun[..(random() as usize % stun.len())].to_vec(),
            // DTLS and SCTP lookalikes.
            2 if !packet.is_empty() => packet[0] = 22,
            3 if !packet.is_empty() => packet[0] = 23,
            _ => {}
        }
        let _ = noise.send_to(&packet, table.address);
    }
    let _ = noise.send_to(&vec![0; 9000], table.address);

    // A connected guest who sends nonsense loses only its own connection.
    let mut rude = table.greeted();
    rude.write(false, b"{\"id\":1,\"op\":");
    rude.pump(Duration::from_secs(1), |_| false);
    assert!(
        rude.ask(
            "frame",
            json!({ "key": HOST_KEY, "seq": 0, "commands": [] })
        )
        .is_none()
    );
    let mut binary = table.greeted();
    binary.write(true, b"\x00\x01");
    assert!(
        binary
            .ask(
                "frame",
                json!({ "key": HOST_KEY, "seq": 0, "commands": [] })
            )
            .is_none()
    );
    let mut flood = table.greeted();
    for _ in 0..200 {
        flood.write(false, b"{\"id\":1,\"op\":\"frame\",\"body\":{}}");
    }
    flood.pump(Duration::from_millis(500), |_| false);
    // Answers until the allowance ran out, then nothing.
    assert!(flood.inbox.len() < 100, "{}", flood.inbox.len());
    flood.inbox.clear();
    assert!(
        flood
            .ask(
                "frame",
                json!({ "key": HOST_KEY, "seq": 0, "commands": [] })
            )
            .is_none()
    );

    let mut guest = table.greeted();
    assert_eq!(guest.frame(HOST_KEY)["side"], 0);
}

#[test]
fn a_guest_comes_back_on_a_new_connection() {
    let table = Table::open();
    let mut first = table.greeted();
    let key = first.ask("join", json!({ "code": table.pwd })).unwrap()["ok"]["key"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut host = table.greeted();
    host.frame(HOST_KEY);
    first.frame(&key);
    assert_eq!(host.frame(HOST_KEY)["status"], "playing");
    drop(first);

    // A reload: new connection, same key from sessionStorage.
    let mut again = table.greeted();
    assert_eq!(again.frame(&key)["side"], 1);
    let taken = again.ask("join", json!({ "code": table.pwd })).unwrap();
    assert_eq!(taken["status"], 409);
    drop(again);

    // Without the key, the seat is free again after five silent seconds.
    host.pump(Duration::from_millis(5300), |_| false);
    assert_eq!(host.frame(HOST_KEY)["status"], "paused");
    let mut fresh = table.greeted();
    let joined = fresh.ask("join", json!({ "code": table.pwd })).unwrap();
    let new_key = joined["ok"]["key"].as_str().unwrap().to_owned();
    assert_ne!(new_key, key);
    assert_eq!(fresh.frame(&new_key)["status"], "playing");
    assert!(fresh.frame(&key).is_null());
}

#[test]
fn fingerprints_are_written_without_padding() {
    assert_eq!(base64url(&[0xfb, 0xff, 0x00]), "-_8A");
    assert_eq!(base64url(&[0x61]), "YQ");
    assert_eq!(decode(&base64url(&[9; 32])), [9; 32]);
}

#[test]
fn the_porter_counts_every_device_on_its_own() {
    let start = Instant::now();
    let mut porter = Porter::new(start);
    let loud: IpAddr = "192.168.1.7".parse().unwrap();
    let calm: IpAddr = "192.168.1.8".parse().unwrap();
    let passed = (0..5000).filter(|_| porter.admits(loud, start)).count();
    assert_eq!(passed, DEVICE.1 as usize);
    assert!(porter.admits(calm, start));
    let later = start + Duration::from_secs(1);
    let passed = (0..5000).filter(|_| porter.admits(loud, later)).count();
    assert_eq!(passed, DEVICE.0 as usize);

    // Invented senders fill the list but not the memory, and leave it again.
    for i in 0..2000u32 {
        porter.admits(IpAddr::V4(Ipv4Addr::from(0x0a00_0000 + i)), later);
    }
    assert_eq!(porter.devices.len(), MAX_DEVICES);
    let much_later = later + SILENCE_LIMIT;
    assert!(porter.admits("10.9.9.9".parse().unwrap(), much_later));
    assert_eq!(porter.devices.len(), 1);
}

/// Ein anderes Gerät flutet den Port, während ein Gast spielt.
#[test]
#[cfg(target_os = "linux")]
fn a_flood_from_elsewhere_does_not_end_a_match() {
    let table = Table::open();
    let mut guest = table.greeted();
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flood = std::thread::spawn({
        let (done, address, ufrag) = (done.clone(), table.address, table.ufrag.clone());
        move || {
            let noise = Socket::bind("127.0.0.2:0").unwrap();
            let mut stun = vec![0x00, 0x01, 0x00, 0x20, 0x21, 0x12, 0xa4, 0x42];
            stun.extend([7; 12]);
            stun.extend([0x00, 0x06, 0x00, 0x0d]);
            stun.extend(format!("{ufrag}:abcd").bytes());
            stun.extend([0; 3]);
            stun.extend([0x00, 0x08, 0x00, 0x14]);
            stun.extend([1; 20]);
            while !done.load(std::sync::atomic::Ordering::Relaxed) {
                for _ in 0..20 {
                    let _ = noise.send_to(&stun, address);
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    });
    std::thread::sleep(Duration::from_millis(300));
    for _ in 0..20 {
        assert_eq!(guest.frame(HOST_KEY)["side"], 0);
    }
    done.store(true, std::sync::atomic::Ordering::Relaxed);
    flood.join().unwrap();
}
