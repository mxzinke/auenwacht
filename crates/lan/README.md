# Der Herold von Auenwacht

Mit der [Ausgabe für daheim](https://github.com/mxzinke/auenwacht/releases/latest) genügt für den Gastgeber **Zu zweit → Gast einladen**. Der Gast öffnet das Zeichen im Brief mit der Kamera, oder er tippt die kurze Anschrift und nennt die Losung. [Das Buch des Burgvogts](../../docs/BUCH.md#der-zweikampf-daheim) erklärt die Waffenruhe und die Rückkehr.

## Der Herold ohne Burghof

Für zwei Spieler mit je einem Browser gibt es außerdem das eigenständige Programm `auenwacht-lan`. Es hält die Partie beim Gastgeber und liefert die ganze Webausgabe von dort. Die veröffentlichten Archive enthalten das Programm bereits. Für den Bau in der Werkstatt im Hauptverzeichnis ausführen.

```sh
npm ci
rustup target add wasm32-unknown-unknown
npm run build
cargo run --locked -p auenwacht-lan --release -- --karte forst --modus banner --ruhe 60
```

Ohne Vorgaben beginnt ein Burgduell im Königsforst mit einer Minute Burgfrieden. Mögliche Werte sind `--karte aue|forst`, `--modus burg|banner` und `--ruhe 0…1800` in Sekunden.

* Die ersten beiden Links gehören ausschließlich dem Gastgeber. Beide enthalten seinen Schlüssel. Der erste führt über die https-Seite und den Datenkanal von jedem Gerät im Haus zum ersten Platz, der zweite (`http://127.0.0.1:28470/#host=<hostKey>`) gilt für einen Browser auf demselben Rechner.
* Der Gast bekommt den Link zur https-Seite. Wer ihn nicht öffnen kann, tippt eine der kurzen Anschriften und nennt die sechs Zeichen der Losung.
* Die Seite entfernt jeden Link aus der Adresszeile und merkt ihn sich für diesen Tab.

Strg+C beendet die Partie. Ist Port 28470 belegt, wählt das System einen freien. Das Programm bettet `dist/` beim Bau ein. Ohne fertige Webausgabe funktionieren die Rust-Tests, der Gast sieht dann nur einen Hinweis auf die fehlende Ausgabe.

## In der Desktop-App

Die Desktop-App liefert `auenwacht-lan` neben ihrem Programm mit und startet es erst auf Einladung.

```sh
auenwacht-lan --karte aue --modus burg --ruhe 60 --seiten web --json
```

* `--json` schreibt eine Zeile `{"urls":[...],"code":"...","hostKey":"...","hint":"...","link":"https://…#gast=…","local":"http://127.0.0.1:<port>/"}` oder `{"error":"Meldung"}`. `link` ist `null`, wenn kein UDP-Port im lokalen Netz frei war. Der Gastgeber endet, sobald seine Standardeingabe schließt, also auch mit der App.
* `--seiten DIR` liefert die Webausgabe aus einem Ordner statt aus dem eingebetteten Stand. So liegt das Spiel nur einmal im Paket. Ohne das Merkmal `embed` (`--no-default-features`) sucht das Programm von selbst `web/` neben sich.

In Rust lässt sich der Gastgeber auch direkt einbinden.

```rust
let host = auenwacht_lan::Host::with_rules(land, seconds, banners)?; // erst auf Einladung
let info = host.info();                   // {"urls":[...],"code":"...","hostKey":"...","hint":"...","link":...}
let reply = host.frame(&request)?;        // wie POST /api/frame, mit dem hostKey
drop(host);                               // schließt Port, Verbindungen und Thread
```

`Host` ist `Send + Sync`. `host.host_link()` ist der Link für den ersten Platz über den Datenkanal. `urls` enthält die Basisadressen mit abschließendem `/`, die aussichtsreichste zuerst. Ohne Netzwerkverbindung ist die Liste leer. `hint` ist ein fertiger Hinweis zu Firewall und VPN. Fehler kommen als deutsche Meldungen, die das Frontend direkt anzeigen kann.

## Der Datenkanal

Browser zeichnen mit WebGPU nur in sicheren Ursprüngen, `http://192.168.…` ist keiner. Deshalb spielt der Gast auf der https-Seite des Spiels (GitHub Pages) und verbindet sich von dort per WebRTC-Datenkanal direkt mit dem Gastgeber, nach dem Vorbild von libp2p „webrtc-direct“. Es gibt keinen Server dazwischen, kein STUN und kein TURN.

```
https://mxzinke.github.io/auenwacht/#gast=192.168.178.20,10.0.0.5:28470:<fingerabdruck>:<losung>[:<schlüssel>]
```

* Adressen sind die IPv4-Adressen im lokalen Netz, die aussichtsreichste zuerst. Für jede öffnet der Gastgeber einen UDP-Port, möglichst denselben wie für HTTP. IPv6 bleibt außen vor.
* Der Fingerabdruck ist SHA-256 des Zertifikats in Base64url (43 Zeichen). Jede Partie erzeugt ein eigenes ECDSA-Zertifikat.
* Die Losung hat 32 Zeichen: 8 für ICE-`ufrag`, 24 (120 Bit) für ICE-`pwd`. Der Browser zeigt `pwd` nie im Netz, er signiert damit nur seine STUN-Anfragen.
* Der optionale Schlüssel gehört dem Platz des Gastgebers.

Der Gast erzeugt sein Angebot und baut die Antwort des Gastgebers selbst daraus (`src/gate.ts`): `a=ice-lite`, die Kandidaten aus dem Link, `a=setup:passive` und der feste Fingerabdruck. Der Gastgeber ist ICE-lite und DTLS-Server mit [str0m](https://github.com/algesten/str0m) und reinem Rust-Krypto (`src/crypto.rs`, ohne OpenSSL und aws-lc). Eine neue Verbindung entsteht erst für eine STUN-Anfrage, die mit `pwd` signiert ist. Weil der Gastgeber das Zertifikat des Gastes nicht kennen kann, nennt der Gast `pwd` im verschlüsselten Kanal noch einmal, bevor er einen Platz bekommt.

Der Kanal heißt `auenwacht` und trägt Text. Jede Anfrage ist `{"id":1,"op":"…","body":{…}}`, jede Antwort `{"id":1,"ok":{…}}` oder `{"id":1,"error":"Meldung","status":403}`. `op` und `body` entsprechen den HTTP-Aufrufen unten, beide Wege laufen durch dieselbe Schicht (`src/api.rs`) und dieselbe Sitzung.

1. `hello` mit `{"protocol":1,"edition":"0.5.2"}`. Die Antwort nennt `protocol`, `edition` und `accepted`. Nur bei genau gleicher Ausgabe geht es weiter, denn der Gast prüft Bauplätze mit seiner eigenen Engine vor. Sonst sagt er in einem Satz, wer aktualisieren muss, und bekommt keinen Platz. `AUENWACHT_AUSGABE` gibt dem Gastgeber für Proben eine andere Ausgabe.
2. `join` mit `{"code":"<pwd>"}` (die kurze Losung gilt auch) gibt `{"key","side"}`.
3. `frame` wie über HTTP.

Antworten über 60 KiB kommen in Stücken: `+<id> <stück> <anzahl>`, Zeilenumbruch, Text. Nach einem Abbruch baut der Gast mit der nächsten Anfrage eine neue Verbindung und spielt mit seinem Schlüssel aus `sessionStorage` weiter. Ist der Platz inzwischen neu vergeben (`401`), tritt er mit `pwd` erneut bei.

| Grenze | Wert |
| --- | --- |
| Verbindungen | 12, davon 4 je Gerät |
| Bis zum offenen Kanal | 10 s |
| Bis zum Gruß | 5 s |
| Ohne ein Paket | 15 s |
| Nachricht des Gastes | 65 KiB, nur Text |
| Nachrichten | 30 je Sekunde, 60 auf Vorrat |
| UDP-Paket | 2 KiB, nur aus lokalen Netzen |

Wer eine Grenze überschreitet oder Unlesbares schickt, verliert seine Verbindung, die anderen nicht. `AUENWACHT_SEITE` setzt die Basisadresse der Links, etwa `http://localhost:4173/` für Proben. Erlaubt sind `https://…`, `http://localhost:…` und `http://127.0.0.1:…`.

Tippt der Gast die kurze Anschrift, landet er auf `http://…` ohne WebGPU. Dort fragt die Seite nach der Losung und tauscht sie mit `POST /api/invite` gegen den Link zur https-Seite. Der Austausch ist unverschlüsselt wie alles über HTTP.

## HTTP-Schnittstelle

| Aufruf | Anfrage | Antwort |
| --- | --- | --- |
| `GET /api/room` | | `{"lan":true}` |
| `POST /api/join` | `{"code":"ABC234"}` | `{"key":"...","side":1}` |
| `POST /api/frame` | `{"key":"...","seq":0,"commands":[],"have":41}` | `{"patch":{...},"version":42,"side":1,"status":"playing","ack":0,"claim_in":null,"errors":[]}` |
| `POST /api/invite` | `{"code":"ABC234"}` | `{"link":"https://…#gast=…"}` |

`have` nennt den Stand, den der Spieler schon hat. Die Antwort bringt dann nur die Änderungen als `patch` (Aufbau in `src/delta.rs`, Gegenstück `src/patch.ts`), ohne Neuigkeiten gar nichts. Ohne `have` oder nach mehr als 30 verpassten Ständen kommt der ganze Stand als `state`. Zu Beginn eines Zweikampfs sind das 348 statt 9.562 Byte je Tick.

POST-Anfragen brauchen `Content-Type: application/json`. Fehler haben die Form `{"error":"Meldung"}`:

| Status | Bedeutung |
| --- | --- |
| 400 | Anfrage unlesbar, zu viele Befehle, oder `seq` passt nicht zu `commands` |
| 401 | Schlüssel ungültig, neu beitreten |
| 403 | Code falsch, fremde Webseite oder Gerät außerhalb des lokalen Netzes |
| 404 | `invite` ohne Datenkanal |
| 409 | Platz belegt |
| 413 | Anfrage größer als 64 KiB |
| 415 | Anfrage ist nicht als JSON gekennzeichnet |
| 429 | zehn falsche Codes von einem Gerät, eine Minute warten |
| 500 | Die Engine ist abgestürzt, die Partie ist beendet |

### Befehlspakete

Jeder Spieler nummeriert seine Pakete mit Befehlen ab 1. Anfragen ohne Befehle tragen `seq: 0`. `ack` nennt das letzte verarbeitete Paket, nach `ack: 5` folgt also Paket 6.

- Bleibt eine Antwort aus, schickt der Client dasselbe Paket mit derselben Nummer noch einmal. Der Gastgeber führt es nur einmal aus und wiederholt die Antwort samt `errors`.
- Ein Paket mit zu hoher Nummer führt er nicht aus. `ack` bleibt stehen, `errors` nennt die erwartete Nummer.
- Lehnt die Engine einen Befehl ab, steht der Grund in `errors`. Die übrigen Befehle des Pakets gelten, und `ack` zählt weiter.
- Bei `waiting` lehnt der Gastgeber alle Befehle ab. Bei `paused` bleiben `{"type":"surrender"}` und bei abgelaufener Frist auch `{"type":"claim"}` möglich. `ack` zählt auch für abgelehnte Pakete weiter.
- Ein Paket fasst höchstens 256 Befehle.

### Verbindung

Die Partie rechnet mit 10 Ticks pro Sekunde, sobald beide Spieler den ersten Frame geholt haben. Meldet sich einer 5 Sekunden lang nicht, wechselt `status` auf `paused`. Mit seinem nächsten Frame geht es weiter. Bei ununterbrochener Anwesenheit darf die verbliebene Seite nach 120 Sekunden seit dem letzten Kontakt des Gegners den Sieg beanspruchen. Ist sie selbst zurückgekehrt, beginnt die Frist frühestens mit ihrer Rückkehr. `claim_in` ist während der Pause die Zahl der noch fehlenden Sekunden. Der Gastgeber prüft den Anspruch bei jedem Befehl.

Der Gast sollte seinen `key` in `sessionStorage` ablegen. Nach einem Neuladen spielt er damit sofort weiter und liest `ack` aus dem ersten Frame. Ohne den Schlüssel kann er mit dem Code neu beitreten, sobald der Platz 5 Sekunden lang still war. Er bekommt dann einen neuen Schlüssel, der alte verfällt, und `ack` beginnt bei 0. Der Spielstand bleibt erhalten.

Zwei Eigenheiten der Browser betreffen das Frontend, die zweite nur den Weg über HTTP:

- Browser drosseln Zeitgeber in Tabs im Hintergrund, nach einigen Minuten bis auf einen Aufruf pro Minute. Die Partie pausiert dann.
- `http://<IP>` ist kein sicherer Kontext. Service Worker, `crypto.randomUUID` und die Zwischenablage-API fehlen dort. Unter `http://127.0.0.1` funktionieren sie, ein Test nur auf dem eigenen Rechner übersieht das also.

## Sicherheit

Der Gastgeber ist für ein vertrauenswürdiges Heimnetz gedacht. Der Datenkanal ist mit DTLS verschlüsselt und an den Fingerabdruck im Link gebunden. HTTP ist unverschlüsselt, wer dort mitliest, sieht auch die Schlüssel. Wer den Link oder das Zeichen sieht, kann beitreten, solange der Platz frei ist.

- Der Server antwortet über HTTP und UDP nur Geräten aus privaten IPv4-Netzen, Link-Local und `100.64.0.0/10`. Netze, die intern öffentliche Adressen vergeben, etwa an manchen Hochschulen, funktionieren deshalb nicht.
- Er richtet keine Portweiterleitung ein und nutzt kein UPnP.
- `Host` muss eine IP-Adresse oder `localhost` sein, `Origin` muss dazu passen. Das hält fremde Webseiten und DNS-Rebinding fern.
- Die Seite eines Spielers folgt aus seinem Schlüssel. Ein Gast kann nur für sich selbst Befehle geben.
- Webdateien kommen aus einer festen Liste im Programm, nie vom Dateisystem.

Findet der Gast die Adresse nicht, blockiert meist die Firewall des Gastgebers eingehende Verbindungen über TCP oder UDP, ein VPN leitet um, oder das WLAN trennt Geräte voneinander, wie in vielen Gastnetzen.

## Aufbau

| Datei | Aufgabe |
| --- | --- |
| `src/lib.rs` | `Host`: Start, Takt, Ende |
| `src/room.rs` | Plätze, Pausen und Befehlspakete, ohne HTTP und Systemzeit |
| `src/api.rs` | gemeinsame Anfragen für HTTP und Datenkanal, Ausgaben |
| `src/server.rs` | Routen, Schutzprüfungen, Webseite |
| `src/direct.rs` | Datenkanal: UDP, ICE-lite, DTLS, Grenzen |
| `src/crypto.rs` | Krypto für str0m und das Zertifikat der Partie |
| `src/network.rs` | lokale Adressen |
| `src/main.rs` | Programm für zwei Browser |

Die erste Fassung ist auf genau zwei Parteien beschränkt. `scripts/test-duel.sh` prüft unter Linux eine vollständige Bannerwacht mit zwei getrennten Netzwerk-Namensräumen und einer Unterbrechung der Leitung.

`cargo test -p auenwacht-lan` prüft die Sitzungslogik mit künstlicher Zeit, den Gastgeber über echte HTTP-Verbindungen und den Datenkanal mit einem str0m-Gast über 127.0.0.1: Handschlag, falsche Losung, falscher Fingerabdruck, fremde Ausgabe, Müllpakete und Wiedereinstieg. Die Tests für die Pause warten dabei je etwa 6 Sekunden. `tests/gate.spec.ts` spielt dasselbe mit zwei echten Chromium-Gästen über die LAN-Adresse des Rechners.
