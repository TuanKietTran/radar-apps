//! Project Radar desktop app (Dioxus desktop, not Tauri).
//! Bearer token, when present, lives in the OS keyring under
//! service radar-apps / user api-token; it is never logged or written
//! to disk by this app. System tray is optional and not wired yet.
use dioxus::prelude::*;
use radar_ui::RadarApp;

fn api_url() -> String {
    std::env::var("RADAR_API_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".to_string())
}

/// Presence check only; the value stays out of the UI tree until the
/// core adapter needs it for Authorization headers.
fn token_present() -> bool {
    keyring::Entry::new("radar-apps", "api-token")
        .and_then(|entry| entry.get_password())
        .is_ok()
}

fn app() -> Element {
    let _has_token = token_present();
    rsx! { RadarApp { base_url: api_url() } }
}

fn main() {
    dioxus::launch(app);
}
