# Mobile Service Suite (Phase 2)

    npm install
    cargo test --manifest-path core/Cargo.toml   # safety engine
    npm run tauri dev                            # desktop app

`core/` holds the engine, database and mock adapter; `src-tauri/` is the desktop shell.
Device checks are read-only; nothing is flashed. Only service devices you own or are authorised to service.
# mobile-service-suit

## Installers

Every push builds installers; download them from the run's **Artifacts** on the Actions page.
To build on this Mac: `npm run tauri build` (output in `src-tauri/target/release/bundle/`).
The builds are unsigned test builds. Do not distribute them to customers.
See `documentation/compatibility.md` for what has been tried on real devices.
