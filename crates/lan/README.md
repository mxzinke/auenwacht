# auenwacht-lan

Gastgeber für Auenwacht-Duelle im lokalen Netzwerk. Ein Rechner eröffnet die Partie, der zweite Spieler lädt das Spiel im Browser von dort. Es gibt keinen externen Server und keine Konten, und der Gastgeber schickt nichts ins Internet.

## Zwei Browser ohne Desktop-App

```sh
npm run build
cargo run -p auenwacht-lan --release
```

Das Programm zeigt zwei Dinge an:

- den Link für den Gastgeber, `http://127.0.0.1:28470/#host=<hostKey>`. Er enthält den geheimen Schlüssel und bleibt auf diesem Rechner.
- die Adressen und den sechsstelligen Code für den Mitspieler.

Strg+C beendet die Partie. Ist Port 28470 belegt, wählt das System einen freien.

`npm run build` muss zuerst laufen, weil Cargo den Inhalt von `dist/` in das Programm einbettet. Ohne `dist/` laufen Build und Tests trotzdem, im Browser erscheint dann ein Hinweis statt des Spiels.

## In der Desktop-App

```rust
let host = auenwacht_lan::Host::start()?; // öffnet den Port, erst auf Wunsch des Spielers aufrufen
let info = host.info();                   // {"urls":[...],"code":"...","hostKey":"...","hint":"..."}
let reply = host.frame(&request)?;        // wie POST /api/frame, mit dem hostKey
drop(host);                               // schließt Port, Verbindungen und Thread
```

`Host` ist `Send + Sync`. `urls` enthält die Basisadressen mit abschließendem `/`, die aussichtsreichste zuerst. Ohne Netzwerkverbindung ist die Liste leer. `hint` ist ein fertiger Hinweis zu Firewall und VPN. Fehler kommen als deutsche Meldungen, die das Frontend direkt anzeigen kann.

## HTTP-Schnittstelle

| Aufruf | Anfrage | Antwort |
| --- | --- | --- |
| `GET /api/room` | | `{"lan":true}` |
| `POST /api/join` | `{"code":"ABC234"}` | `{"key":"...","side":1}` |
| `POST /api/frame` | `{"key":"...","seq":0,"commands":[]}` | `{"state":{...},"side":1,"status":"playing","ack":0,"errors":[]}` |

POST-Anfragen brauchen `Content-Type: application/json`. Fehler haben die Form `{"error":"Meldung"}`:

| Status | Bedeutung |
| --- | --- |
| 400 | Anfrage unlesbar, zu viele Befehle, oder `seq` passt nicht zu `commands` |
| 401 | Schlüssel ungültig, neu beitreten |
| 403 | Code falsch, fremde Webseite oder Gerät außerhalb des lokalen Netzes |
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
- Bei `waiting` und `paused` verwirft der Gastgeber die Befehle mit einer Meldung in `errors`. `ack` zählt auch dann weiter. Das gilt auch für `surrender`.
- Ein Paket fasst höchstens 256 Befehle.

### Verbindung

Die Partie rechnet mit 10 Ticks pro Sekunde, sobald beide Spieler den ersten Frame geholt haben. Meldet sich einer 5 Sekunden lang nicht, wechselt `status` auf `paused`. Mit seinem nächsten Frame geht es weiter.

Der Gast sollte seinen `key` in `sessionStorage` ablegen. Nach einem Neuladen spielt er damit sofort weiter und liest `ack` aus dem ersten Frame. Ohne den Schlüssel kann er mit dem Code neu beitreten, sobald der Platz 5 Sekunden lang still war. Er bekommt dann einen neuen Schlüssel, der alte verfällt, und `ack` beginnt bei 0. Der Spielstand bleibt erhalten.

Zwei Eigenheiten der Browser betreffen das Frontend:

- Browser drosseln Zeitgeber in Tabs im Hintergrund, nach einigen Minuten bis auf einen Aufruf pro Minute. Die Partie pausiert dann.
- `http://<IP>` ist kein sicherer Kontext. Service Worker, `crypto.randomUUID` und die Zwischenablage-API fehlen dort. Unter `http://127.0.0.1` funktionieren sie, ein Test nur auf dem eigenen Rechner übersieht das also.

## Sicherheit

Der Gastgeber ist für ein vertrauenswürdiges Heimnetz gedacht. Die Verbindung ist unverschlüsselt, wer den Netzverkehr mitliest, sieht auch die Schlüssel.

- Der Server antwortet nur Geräten aus privaten IPv4-Netzen, Link-Local und `100.64.0.0/10`. Netze, die intern öffentliche Adressen vergeben, etwa an manchen Hochschulen, funktionieren deshalb nicht.
- Er richtet keine Portweiterleitung ein und nutzt kein UPnP.
- `Host` muss eine IP-Adresse oder `localhost` sein, `Origin` muss dazu passen. Das hält fremde Webseiten und DNS-Rebinding fern.
- Die Seite eines Spielers folgt aus seinem Schlüssel. Ein Gast kann nur für sich selbst Befehle geben.
- Webdateien kommen aus einer festen Liste im Programm, nie vom Dateisystem.

Findet der Gast die Adresse nicht, blockiert meist die Firewall des Gastgebers eingehende Verbindungen, ein VPN leitet um, oder das WLAN trennt Geräte voneinander, wie in vielen Gastnetzen.

## Aufbau

| Datei | Aufgabe |
| --- | --- |
| `src/lib.rs` | `Host`: Start, Takt, Ende |
| `src/room.rs` | Plätze, Pausen und Befehlspakete, ohne HTTP und Systemzeit |
| `src/server.rs` | Routen, Schutzprüfungen, Webseite |
| `src/network.rs` | lokale Adressen |
| `src/main.rs` | Programm für zwei Browser |

Für mehr als zwei Spieler ändern sich `SEATS` in `room.rs` und das `Game::duel()` in `lib.rs`. Beitritt, Pausen und Pakete zählen schon über alle Plätze.

`cargo test -p auenwacht-lan` prüft die Sitzungslogik mit künstlicher Zeit und den Gastgeber über echte HTTP-Verbindungen. Der Test für die Pause wartet dabei etwa 6 Sekunden.
