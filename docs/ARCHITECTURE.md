# Radar apps architecture

One Rust core, thin shells. The Python Radar server is unchanged; clients
only talk HTTP to it.

## Crates

- `crates/radar-types` — serde types for server payloads (Health, Overview,
  Opportunity/Match/Proposal/Submission rows). Unknown fields are ignored
  so server additions do not break older clients; no `flatten`, so the
  types stay traceable by Crux typegen.
  `parse_list` accepts bare arrays and `{items|results|data|...}` wrappers.
- `crates/radar-core` — Crux app: all client business logic. Shells send
  `Event` (Navigate, Refresh, SetServerUrl, SetHasToken), render `ViewModel`,
  and perform `Effect` (Render, Http). Screens: Overview, Opportunities,
  Matches, Proposals, Submissions, Settings. Refresh issues one GET per
  screen (`/api/overview`, `/api/opportunities`, `/api/matches`,
  `/api/proposals`, `/api/submissions`) against `settings.server_url`.
  Loaded data is cached in the model; a failed refresh sets `error` and keeps
  the cached data (offline-friendly).
- `crates/radar-ffi` — uniffi object `RadarCoreFfi` wrapping the Crux
  bridge: `update(event_bytes)`, `resolve(id, output_bytes)`, `view()`.
  Swift/Kotlin shells generate bindings with the `uniffi-bindgen` bin.
  Tokens stay in shell secure storage (Keychain/Keystore); the shell adds
  auth to HTTP effects it performs. No secrets live in the core.

## Shells

SwiftUI (iOS), Jetpack Compose (Android), Dioxus (web/desktop) render the
same ViewModel. Tauri is ruled out.

## CI

`.github/workflows/ci.yml`: fmt, clippy (`-D warnings`), test jobs.
`scripts/ci-local.sh` runs it under act with host toolchains mounted.
