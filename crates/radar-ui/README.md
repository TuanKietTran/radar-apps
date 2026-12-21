# radar-ui, web and desktop

Shared Dioxus components for Project Radar, plus the web and desktop
entry points that render them.

- `crates/radar-ui` - components, theme and view models. Data comes
  through the adapter trait in `model.rs`; until `radar-core` lands in
  this workspace the apps use its mock implementation, which never
  claims a live connection. Switching to core means implementing the
  same trait over the core view models.
- `apps/web` - Dioxus web, served separately from the Radar API. The
  API origin is baked at build time with `RADAR_API_URL` (default
  `http://127.0.0.1:8000`); the server must allow the web origin via
  CORS (`RADAR_CORS_ORIGINS`). No token is baked in.
- `apps/desktop` - Dioxus desktop. `RADAR_API_URL` is read at runtime.
  The bearer token lives in the OS keyring (service `radar-apps`,
  user `api-token`) and is never logged or written to disk. System
  tray is optional and not wired yet.

## Checks

```sh
cargo test -p radar-ui
cargo check -p radar-desktop
cargo check -p radar-web --target wasm32-unknown-unknown
cargo clippy -p radar-ui -p radar-web -p radar-desktop --all-targets
cargo fmt --all --check
```

Serving the web app needs the Dioxus CLI (`dx serve` in `apps/web`),
which is not required for the checks above.
