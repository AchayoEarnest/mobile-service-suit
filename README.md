# Mobile Service Suite (Phase 2)

    npm install
    cargo test --manifest-path core/Cargo.toml   # safety engine
    npm run tauri dev                            # desktop app

`core/` holds the engine, database and mock adapter; `src-tauri/` is the desktop shell.
No real device is contacted yet. Only service devices you own or are authorised to service.
# mobile-service-suit
