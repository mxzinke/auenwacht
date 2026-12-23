# Security

Please report a weakness privately through [Security → Report a vulnerability](https://github.com/mxzinke/auenwacht/security/advisories/new) and not in a public issue.

The parts worth a close look are save files from strangers (`Game::restore`), the server for duels in a home network (`crates/lan`), invitation letters (`src/letters.ts`) and the desktop shell with its signed updates (`desktop/main.mjs`, `desktop/update.mjs`). The server for duels is meant for a trusted home network and speaks plain HTTP.

Only the latest release gets fixes.
