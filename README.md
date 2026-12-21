# Radar apps

Native and web clients for Project Radar (job radar). One Rust core, thin
native shells, Dioxus for web and desktop, backed by the Radar server.
See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Layout

- `crates/radar-types` — serde types for server payloads.
- `crates/radar-core` — Crux app: all client business logic
  (Event / ViewModel / Effect).
- `crates/radar-ffi` — uniffi bridge (`RadarCoreFfi`) for Swift/Kotlin shells.
- `apps/` — shells (SwiftUI iOS, Jetpack Compose Android, Dioxus web/desktop).

## Develop

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

CI (`.github/workflows/ci.yml`) runs exactly those three jobs.
`scripts/ci-local.sh` runs the workflow locally under act, reusing host
Rust toolchains.

## Generate shared types

Crux typegen emits Swift, Java, and TypeScript types for Event/ViewModel:

```sh
cargo run -p radar-core --features typegen --bin typegen -- <out-dir>
```

Output: `<out-dir>/swift`, `<out-dir>/java`, `<out-dir>/typescript`.

## Generate FFI bindings

```sh
cargo build -p radar-ffi
cargo run -p radar-ffi --bin uniffi-bindgen -- generate \
  --library target/debug/libradar_ffi.so --language swift --out-dir <out-dir>
```

Use `--language kotlin` for Android. Library filename varies by platform
(`.so` / `.dylib` / `.dll`).

## Security

Tokens stay in shell secure storage (Keychain/Keystore). The core never
stores secrets; the shell adds auth to HTTP effects it performs.
