//! Project Radar web app. Served separately from the Radar API, so the
//! API must allow this origin via CORS (RADAR_CORS_ORIGINS on the server).
//! API origin is baked at build time with RADAR_API_URL; default is the
//! local Radar server. No token is baked in: login goes through
//! POST /api/auth/token and the bearer token stays in memory only.
use dioxus::prelude::*;
use radar_ui::RadarApp;

const API_URL: &str = match option_env!("RADAR_API_URL") {
    Some(url) => url,
    None => "http://127.0.0.1:8000",
};

fn app() -> Element {
    rsx! { RadarApp { base_url: API_URL.to_string() } }
}

fn main() {
    dioxus::launch(app);
}
