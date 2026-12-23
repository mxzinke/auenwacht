# Security

Please report a weakness privately through [Security → Report a vulnerability](https://github.com/mxzinke/auenwacht/security/advisories/new) and not in a public issue.

The parts worth a close look are save files from strangers (`Game::restore`), the server for duels in a home network (`crates/lan`), invitation letters (`src/letters.ts`) and the signed updates of the desktop app (`src-tauri/src/updates.rs`). The server for duels is meant for a trusted home network and speaks plain HTTP.

Only the latest release gets fixes.
