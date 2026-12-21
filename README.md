# Auenwacht

Eigenständiges mittelalterliches 3D-Aufbaustrategiespiel für macOS, Linux und den Browser. Ein gemeinsamer Rust-Kern berechnet Wirtschaft, Wegfindung, Befestigungen und Truppkämpfe. Im LAN übernimmt ein Rechner die Simulation für beide Spieler.

* [Spielidee, Recherche und Grafik](docs/ENTWURF.md)
* [LAN-Gastgeber](crates/lan/README.md)
* [MIT-Lizenz](LICENSE)

Den Kern und den LAN-Gastgeber mit einem aktuellen stabilen Rust prüfen.

```sh
cargo test -p auenwacht-engine -p auenwacht-lan
```
