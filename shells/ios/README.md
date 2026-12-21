# Radar iOS shell

SwiftUI shell over the Rust core (`crates/radar-core`, Crux) via the
shared FFI crate (`crates/radar-ffi`, uniffi). No business logic in
Swift: views render core ViewModels and forward events; the shell only
executes HTTP effects the core emits and stores the bearer token in
the Keychain. The app talks only to the Radar server (default
`http://127.0.0.1:8000`); submissions queue through the server send
gate. Real submissions are never enabled from the shell.

## Layout

- `Package.swift` - Swift package `RadarShell` (iOS 17+, macOS 14+).
- `Sources/RadarBridge/` - Foundation-only boundary: `RadarCoreBridge`
  protocol, `CoreEvent`, `HttpEffect`, view models, `TokenStore`
  (Keychain on Apple platforms), `HttpEffectExecutor`, and
  `StubCoreBridge` standing in until the generated bindings land.
- `Sources/RadarUI/` - SwiftUI screens: Overview, Opportunities,
  Matches, Proposals, Outbox tabs, Settings tab (server URL, token).
  Guarded with `canImport(SwiftUI)` so the package builds on Linux.
- `App/RadarApp.swift` - `@main` entry for the Xcode app target.
- `Tests/RadarBridgeTests/` - bridge/token/executor tests.

## Build and test (Linux or macOS)

```sh
cd shells/ios
swift build
swift test
```

This verifies RadarBridge and the tests. RadarUI type-checks only
where SwiftUI exists (macOS/Xcode); on Linux its files parse but are
inactive.

## Run on iOS (macOS + Xcode)

1. Build the core FFI XCFramework from `crates/radar-ffi` once core
   lands it (see below); until then the stub core renders empty lists.
2. In Xcode, create an iOS App target (SwiftUI, iOS 17+), replace its
   generated app file with `App/RadarApp.swift`.
3. Add this folder as a local Swift package and link the `RadarUI`
   product to the app target.
4. For a local Radar server over plain HTTP, allow local networking in
   the app Info.plist: `NSAppTransportSecurity` ->
   `NSAllowsLocalNetworking = YES`. Use HTTPS for any remote server.
5. Run on simulator/device, open the Settings tab, set the server URL and save
   the bearer token (stored in Keychain, this-device-only).

## Switching to radar-ffi

When `crates/radar-ffi` publishes its public API and generated Swift
bindings:

1. Add the generated bindings + XCFramework as a package dependency
   (binary target) in `Package.swift`.
2. Implement `RadarCoreBridge` in a new `UniffiCoreBridge.swift`:
   forward `CoreEvent` to the core, publish its ViewModel, and run
   emitted HTTP effects through `HttpEffectExecutor`, reporting results
   back as events. Consume only the crate's public API.
3. Replace the hand-written view-model/event types with the generated
   typegen types, delete `StubCoreBridge`, and point
   `RadarStore.makeDefault()` at the real bridge.

## Verification status

- Verified on Linux (Swift 6.4.3): `swift build`, `swift test`.
- UNVERIFIED: SwiftUI screens compiling/rendering (no Xcode here).
- UNVERIFIED: Keychain token storage on device (Security framework
  code is compile-guarded; only the in-memory store is tested).
- UNVERIFIED: generated Crux/uniffi bindings (core skeleton pending).
