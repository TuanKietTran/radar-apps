# Radar Android shell

Jetpack Compose shell for Job Radar. Screens mirror the Crux core
ViewModels; the shell holds no business logic.

## Status

Build UNVERIFIED: the dev VM has Java 25 but no Android SDK, Gradle,
or Kotlin toolchain, so nothing here has been compiled yet. First
build happens on a machine with Android Studio / the Android SDK.

The core is stubbed. `RadarCore` (core/RadarCore.kt) is the seam:
events go in (`RadarEvent`), view models come out
(`StateFlow<RadarViewModel>`). `StubRadarCore` holds navigation and
settings echoes only; lists render their empty states. Switch to the
real core by implementing `RadarCore` over the generated uniffi
bindings from `crates/radar-ffi` and swapping the constructor call
in `MainActivity` — no UI changes needed.

## Layout

- `app/src/main/java/cloud/mashallow/radar/MainActivity.kt` — entry,
  wires TokenStore + core into Compose.
- `.../core/RadarCore.kt` — event/ViewModel contract + interface.
- `.../core/StubRadarCore.kt` — placeholder core.
- `.../data/TokenStore.kt` — bearer token + server URL in
  EncryptedSharedPreferences (Android Keystore master key).
- `.../ui/RadarApp.kt` — bottom navigation (Overview, Opportunities,
  Matches, Proposals, Outbox, Settings) and screens.
- `.../ui/Theme.kt` — Material 3 theme.
- `gradle/libs.versions.toml` — version catalog (AGP 8.7.3,
  Kotlin 2.0.21, Compose BOM 2024.12.01).

App id `cloud.mashallow.radar`, minSdk 26, target/compileSdk 35.

## Build

Prereqs: JDK 17+, Android SDK platform 35, build-tools 35.

There is no committed `gradlew` yet (only
`gradle/wrapper/gradle-wrapper.properties`, Gradle 8.9). Generate it
once with a system Gradle or by opening the folder in Android Studio:

    cd shells/android
    gradle wrapper --gradle-version 8.9
    ./gradlew :app:assembleDebug

Install on an emulator/device:

    ./gradlew :app:installDebug

## Server connection

Default server URL is `http://10.0.2.2:8000` (emulator host loopback,
set as `DEFAULT_SERVER_URL` in `app/build.gradle.kts`). Change it in
the Settings tab; the value and the bearer token persist via
TokenStore. Cleartext is scoped by
`app/src/main/res/xml/network_security_config.xml`; use HTTPS for any
non-local server.
