# Ausgaben bauen und veröffentlichen

Hier steht, wie aus dem Quelltext fertige Pakete werden. Für die tägliche Arbeit am Spiel reicht [Mitwirken](../CONTRIBUTING.md).

## Bau der Webausgabe

```sh
npm run build
npm run preview
```

Die Webausgabe liegt in `dist/`. Vite nutzt relative Wege, auch für Schriften, Bilder und WebAssembly. [offline.mjs](../scripts/offline.mjs) erzeugt zu jedem Stand ein eigenes Verzeichnis der benötigten Dateien. Alte Stände werden erst abgelöst, wenn die vorherige Ausgabe geschlossen wurde. Die erste Seite muss vollständig geladen sein. Für den Betrieb ohne Netz und für die Installation wird HTTPS oder localhost benötigt. Ein lokaler Gast erhält das Spiel von seinem Gastgeber über HTTP.

## Fassungen für daheim

Auf dem Mac werden die Xcode-Werkzeuge gebraucht. Unter Linux müssen die [Voraussetzungen für Tauri 2](https://v2.tauri.app/start/prerequisites/) erfüllt sein. Auf Debian und Ubuntu etwa so.

```sh
sudo apt-get install build-essential pkg-config libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf libssl-dev libxdo-dev
```

Nach der Vorbereitung der Webausgabe startet `npm run desktop` das Spiel in der Werkstatt. Für eine eigenständig spielbare Fassung unter Linux auf x86-64 dienen diese Schritte.

```sh
npm run package -- --bundles deb
cargo build --locked --release -p auenwacht-lan
scripts/linux-bundle.sh
```

Auf einem Mac ab macOS 13 geht es so.

```sh
npm run package -- --bundles app
cargo build --locked --release -p auenwacht-lan
```

Der Tauri-Aufruf erstellt die Webausgabe vor dem Einbinden neu. Ein bloßes `cargo build -p auenwacht` benutzt die Entwicklungsadresse. Das einzelne Programm [auenwacht-lan](../crates/lan/README.md) bettet ebenfalls den letzten Stand von `dist/` ein. Baut die Webausgabe immer zuerst. Beides lässt sich nach dem Bau ohne laufende Entwicklungsumgebung spielen.

### Gemeinsames Mac-Paket für Intel und Apple Silicon

Für die erste Veröffentlichung wurde das Paket unter Linux mit [cargo-portable 0.9.1](https://github.com/messense/cargo-portable/blob/main/docs/guides/macos.md) und [rcodesign 0.29.0](https://github.com/indygreg/apple-platform-rs) erzeugt. Beide Programme müssen im Suchpfad liegen. Dazu werden Python 3, zip und tar gebraucht.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build
AUENWACHT_PORTABLE=1 MACOSX_DEPLOYMENT_TARGET=13.0 cargo portable build --locked --release \
  -p auenwacht-lan -p auenwacht --features tauri/custom-protocol \
  --target universal2-apple-darwin.13.0 --audit
scripts/macos-bundle.sh
```

Der Schalter `AUENWACHT_PORTABLE` ergänzt die Beschreibung von OSAKit, die dem kleinen SDK fehlt. Die Pakete liegen danach unter `target/release-archives/`. Sind beide Pakete fertig, unterschreibt `node scripts/update-feed.mjs --sign` sie für den Herold und legt `latest.json` daneben. Ohne diese Datei erfahren installierte Spiele nichts von der neuen Ausgabe. Die Signatur ist ad hoc. Der [Paketprüfer](../scripts/check-macos.py) kontrolliert die versiegelten Seiten beider Fassungen und die eingebundenen Dateien. Zum Hintergrund siehe [Apple TN3126](https://developer.apple.com/documentation/technotes/tn3126-inside-code-signing-hashes) und die [XNU-Datenstrukturen](https://github.com/apple-oss-distributions/xnu/blob/main/osfmk/kern/cs_blobs.h). Auf einem Mac gehört zusätzlich `codesign --verify --deep --strict --verbose=2 Auenwacht.app` und ein echter Start zur Prüfung. Es liegt keine Apple-Notarisierung vor. macOS kann die geladene App deshalb zurückweisen.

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
```

* Der gesonderte Langtest vergleicht 191 520 Paarungen gespiegelter Bauplätze in beiden Landschaften. Für mögliche Regeln zu Land, Sieg und Nachschub siehe [crates/engine/tests](../crates/engine/tests).
* Die Prüfungen im Browser reichen vom ersten Bauauftrag bis zur Wiederkehr ohne Netz. Sie benutzen die gebaute Fassung. Wenn die Datei für den Gastgeber fehlt, wird die Zweikampfprobe übersprungen.
* Der Test mit zwei getrennten Netzen läuft unter Linux mit unprivilegierten Benutzer- und Netzwerk-Namensräumen, iproute2 und util-linux. Ruft nach dem Bau **`scripts/test-duel.sh`** auf. Zwei Chromium-Prozesse spielen die Bannerwacht über ein isoliertes Leitungspaar ohne Weg ins Internet bis zum Sieg. Die Probe unterbricht unterwegs die Verbindung und vergleicht am Ende beide Chroniken. Sie verändert die Anschlüsse des Rechners nicht.
* Mit `DEMO_URL=https://mxzinke.github.io/auenwacht/ npx playwright test tests/game.spec.ts` lässt sich dieselbe Einzelspielerprobe auf der veröffentlichten Ausgabe ausführen. Für lokale Proben kann `CHROMIUM` den Pfad zum Browser und `AUENWACHT_HOST` die Datei des Gastgebers vorgeben.

## Bilder und Belege

[Die Herkunft von Grafik und Klängen](ASSETS.md) ist gesondert beschrieben. `node scripts/chronicle.mjs` nimmt die fünf Spielansichten im Buch direkt aus der laufenden Fassung auf. Der Zugang zur laufenden Partie für diese Aufnahmen steht nur während der Entwicklung zur Verfügung.

Bei Änderungen der Rust-Abhängigkeiten die Hinweise mit cargo-about 0.9.3 nach vollständigem `cargo fetch --locked` erneuern. Die örtlichen Pfade aus den Metadaten werden nicht ausgegeben.

```sh
cargo about generate --locked --offline --workspace scripts/notices.hbs -o target/notices.txt
node scripts/notices.mjs
```

## Veröffentlichen

Der Zweig `gh-pages` enthält nur den fertig gebauten Inhalt. In den Einstellungen für GitHub Pages ist die Wurzel dieses Zweigs gewählt. Nach abgeschlossenen Proben und einem eingecheckten Stand zuerst `npm run build` ausführen. Prüft den Zielort mit `git remote get-url origin`. **`scripts/publish-pages.sh --publish`** überträgt die neue Ausgabe nach `origin/gh-pages`. Das Skript arbeitet mit einem getrennten Index und erhält die Vorgeschichte. Eine Seite mit neuem Stand lässt sich am Schlüssel in `sw.js` erkennen.

Die [Webprüfung](../.github/workflows/web.yml) und der [Bau für Mac und Linux](../.github/workflows/desktop.yml) sind zusätzlich für GitHub Actions beschrieben. Für das Fertigen und Ausliefern der ersten Fassung wurden die örtlichen Werkzeuge benutzt.
