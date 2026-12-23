# Ausgaben bauen und veröffentlichen

Hier steht, wie aus dem Quelltext fertige Pakete werden. Für die tägliche Arbeit am Spiel reicht [Mitwirken](../CONTRIBUTING.md).

## Bau der Webausgabe

```sh
npm run build
npm run preview
```

Die Webausgabe liegt in `dist/`. Vite nutzt relative Wege, auch für Schriften, Bilder und WebAssembly. [offline.mjs](../scripts/offline.mjs) erzeugt zu jedem Stand ein eigenes Verzeichnis der benötigten Dateien. Alte Stände werden erst abgelöst, wenn die vorherige Ausgabe geschlossen wurde. Die erste Seite muss vollständig geladen sein. Für den Betrieb ohne Netz und für die Installation wird HTTPS oder localhost benötigt. Ein lokaler Gast erhält das Spiel von seinem Gastgeber über HTTP.

## Fassungen für daheim

Die Fassung für daheim ist eine schlanke Hülle aus [Electron](https://www.electronjs.org) um dieselbe Webausgabe. Die Spielregeln laufen dort wie im Browser als WebAssembly. Nach `npm run build` öffnet `npm run desktop` das Spiel in der Werkstatt. Für den Zweikampf sucht es den Gastgeber unter `target/release/auenwacht-lan` oder in `AUENWACHT_HOST`.

Alle Pakete entstehen unter Linux auf x86-64. Gebraucht werden Node, Rust, Python 3, `unzip`, `zip`, `tar` und `dpkg-deb`. [desktop/build.mjs](../desktop/build.mjs) lädt die angegebene Electron-Fassung, prüft sie gegen die mitgelieferten Prüfsummen und setzt die App zusammen. Electron bringt nur die Sprachen Deutsch und Englisch mit, die Webausgabe liegt einmal im Paket. Auch der Gastgeber `auenwacht-lan` liest sie von dort.

```sh
npm ci
npm run build
scripts/linux-bundle.sh      # .deb und .tar.gz, dazu der Gastgeber für zwei Browser
scripts/windows-bundle.sh    # .zip für Windows x64, braucht gcc-mingw-w64-x86-64
xvfb-run -a node tests/desktop.mjs
```

Die Probe startet die gebaute App mit SwiftShader, beginnt eine Partie, speichert, beendet und öffnet sie wieder. Sie eröffnet einen Zweikampf, lässt einen zweiten Browser über die kurze Anschrift, die Losung und den Datenkanal beitreten und prüft, dass der Gastgeber mit der App endet. Dazu kommen die Siegel des Herolds mit einem eigenen Probeschlüssel. Ein Pfad als Argument prüft eine andere Datei, etwa `/usr/bin/auenwacht` nach dem Einrichten des `.deb`. Die Windows-Fassung ist ungeprüft.

### Gemeinsames Mac-Paket für Intel und Apple Silicon

Den Gastgeber für beide Prozessoren baut [cargo-portable 0.9.1](https://github.com/messense/cargo-portable/blob/main/docs/guides/macos.md), ohne eingebettete Seiten. Signiert wird ad hoc mit [rcodesign 0.29.0](https://github.com/indygreg/apple-platform-rs). Liegt es nicht im Suchpfad, nennt `RCODESIGN` die Datei.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build
MACOSX_DEPLOYMENT_TARGET=13.0 cargo portable build --locked --release -p auenwacht-lan \
  --no-default-features --target universal2-apple-darwin.13.0
scripts/macos-bundle.sh
```

Das Paket bekommt die Laufzeithärtung mit den Berechtigungen für V8 (`desktop/entitlements.plist`). `AUENWACHT_RUNTIME=0` lässt sie weg. Der [Paketprüfer](../scripts/check-macos.py) kontrolliert die versiegelten Seiten aller Programme, Helfer und Bibliotheken und die eingebundenen Dateien. Zum Hintergrund siehe [Apple TN3126](https://developer.apple.com/documentation/technotes/tn3126-inside-code-signing-hashes) und die [XNU-Datenstrukturen](https://github.com/apple-oss-distributions/xnu/blob/main/osfmk/kern/cs_blobs.h). Auf einem Mac gehört zusätzlich `codesign --verify --deep --strict --verbose=2 Auenwacht.app` und ein echter Start zur Prüfung. Es liegt keine Apple-Notarisierung vor. macOS kann die geladene App deshalb zurückweisen.

### Der Herold

Die Pakete liegen danach unter `target/release-archives/`. Sind die Pakete für Linux und Mac fertig, unterschreibt `node scripts/update-feed.mjs --sign` sie und legt `latest.json` daneben. Der Schlüssel liegt in `TAURI_SIGNING_PRIVATE_KEY_PATH` oder `~/.config/auenwacht/updates.key`, das Kennwort in `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Der öffentliche Schlüssel steht in `package.json` unter `desktop.pubkey`. Ohne `latest.json` erfahren installierte Spiele nichts von der neuen Ausgabe.

Das Format entspricht dem Updater von Tauri 2, samt Version im unterschriebenen Kommentar. Installierte Fassungen 0.5.x laden darum `Auenwacht-Mac.app.tar.gz` und `Auenwacht-Linux-amd64.deb` und wechseln so zur neuen Hülle. Die Chroniken liegen am selben Ort und werden wiedergefunden. Einstellungen und Hinweise aus dem alten Webview gehen verloren. `node scripts/update-feed.mjs --verify DIR` prüft eine geladene Veröffentlichung.

## Alle Proben

```sh
npm run format:check
cargo fmt --all -- --check
cargo clippy --locked -p auenwacht-engine -p auenwacht-lan -p auenwacht-web --all-targets -- -D warnings
cargo test --locked -p auenwacht-engine -p auenwacht-lan
cargo test --locked --release -p auenwacht-engine --test strategy -- --ignored
npm run build
cargo build --locked --release -p auenwacht-lan
npx playwright install chromium
npm run test:web
scripts/linux-bundle.sh && xvfb-run -a node tests/desktop.mjs
```

* Der gesonderte Langtest vergleicht 191 520 Paarungen gespiegelter Bauplätze in beiden Landschaften. Für mögliche Regeln zu Land, Sieg und Nachschub siehe [crates/engine/tests](../crates/engine/tests).
* Die Prüfungen im Browser reichen vom ersten Bauauftrag bis zur Wiederkehr ohne Netz. Sie benutzen die gebaute Fassung. Wenn die Datei für den Gastgeber fehlt, wird die Zweikampfprobe übersprungen.
* Der Test mit zwei getrennten Netzen läuft unter Linux mit unprivilegierten Benutzer- und Netzwerk-Namensräumen, iproute2 und util-linux. Ruft nach dem Bau **`scripts/test-duel.sh`** auf. Zwei Chromium-Prozesse spielen die Bannerwacht über ein isoliertes Leitungspaar ohne Weg ins Internet bis zum Sieg. Die Probe unterbricht unterwegs die Verbindung und vergleicht am Ende beide Chroniken. Sie verändert die Anschlüsse des Rechners nicht.
* Mit `DEMO_URL=https://mxzinke.github.io/auenwacht/ npx playwright test tests/game.spec.ts` lässt sich dieselbe Einzelspielerprobe auf der veröffentlichten Ausgabe ausführen. Für lokale Proben kann `CHROMIUM` den Pfad zum Browser und `AUENWACHT_HOST` die Datei des Gastgebers vorgeben. `AUENWACHT_SEITE` lenkt die Links des Gastgebers von GitHub Pages auf eine andere Seite, etwa `http://127.0.0.1:4173/`.

## Bilder und Belege

[Die Herkunft von Grafik und Klängen](ASSETS.md) ist gesondert beschrieben. `node scripts/chronicle.mjs` nimmt die fünf Spielansichten im Buch direkt aus der laufenden Fassung auf. Der Zugang zur laufenden Partie für diese Aufnahmen steht nur während der Entwicklung zur Verfügung.

Bei Änderungen der Rust-Abhängigkeiten die Hinweise mit cargo-about 0.9.3 nach vollständigem `cargo fetch --locked` erneuern. Die örtlichen Pfade aus den Metadaten werden nicht ausgegeben.

```sh
cargo about generate --locked --offline --workspace scripts/notices.hbs -o target/notices.txt
node scripts/notices.mjs
```

## Veröffentlichen

Der Zweig `gh-pages` enthält nur den fertig gebauten Inhalt. In den Einstellungen für GitHub Pages ist die Wurzel dieses Zweigs gewählt. Nach abgeschlossenen Proben und einem eingecheckten Stand zuerst `npm run build` ausführen. Prüft den Zielort mit `git remote get-url origin`. **`scripts/publish-pages.sh --publish`** überträgt die neue Ausgabe nach `origin/gh-pages`. Das Skript arbeitet mit einem getrennten Index und erhält die Vorgeschichte. Eine Seite mit neuem Stand lässt sich am Schlüssel in `sw.js` erkennen.

Die [Webprüfung](../.github/workflows/web.yml), der [Bau für Linux, Windows und Mac](../.github/workflows/desktop.yml) und die [Mac-Probe](../.github/workflows/mac.yml) sind zusätzlich für GitHub Actions beschrieben. Für das Fertigen und Ausliefern der ersten Fassung wurden die örtlichen Werkzeuge benutzt.
