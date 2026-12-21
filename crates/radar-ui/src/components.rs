use crate::model::{count_label, score_class, MockSource, RadarSource, Row, Screen, Snapshot};
use crate::theme::CSS;
use dioxus::prelude::*;

#[component]
pub fn Stat(label: String, value: String) -> Element {
    rsx! {
        div { class: "panel", style: "margin-top:0",
            div { class: "stat-label", "{label}" }
            div { class: "stat-value", "{value}" }
        }
    }
}

#[component]
pub fn RowItem(row: Row) -> Element {
    let score = row
        .score
        .map(|s| s.to_string())
        .unwrap_or_else(|| "-".to_string());
    rsx! {
        div { class: "row", key: "{row.id}",
            div { class: "row-main",
                div { class: "row-title", "{row.title}" }
                div { class: "row-meta", "{row.meta}" }
            }
            span { class: "row-status", "{row.status}" }
            span { class: score_class(row.score), "{score}" }
        }
    }
}

#[component]
fn StatusBanner(snap: Snapshot) -> Element {
    if let Some(err) = snap.error.clone() {
        return rsx! { div { class: "banner error", "{err}" } };
    }
    let state = if snap.connected {
        "Connected"
    } else {
        "Not connected"
    };
    let base = snap
        .base_url
        .clone()
        .unwrap_or_else(|| "No server configured".to_string());
    rsx! { div { class: "banner", "{state} - {base}" } }
}

#[component]
fn Page(screen: Screen, snap: Snapshot) -> Element {
    let panel_title = match screen {
        Screen::Overview => "Needs you",
        Screen::Opportunities => "Opportunity explorer",
        Screen::Matches => "Matches",
        Screen::Proposals => "Proposal workshop",
        Screen::Submissions => "Submissions outbox",
        Screen::Settings => "Settings",
    };
    rsx! {
        StatusBanner { snap: snap.clone() }
        if screen == Screen::Overview {
            div { class: "stats",
                Stat { label: "Opportunities".to_string(), value: count_label(snap.opportunities) }
                Stat { label: "Matches".to_string(), value: count_label(snap.matches) }
                Stat { label: "Proposals".to_string(), value: count_label(snap.proposals) }
                Stat { label: "Queued".to_string(), value: count_label(snap.queued) }
            }
        }
        section { class: "panel",
            h2 { "{panel_title}" }
            if snap.rows.is_empty() {
                if screen == Screen::Settings {
                    p { class: "empty", "Server URL and bearer token are set by the host app. Tokens live in secure storage, never in code." }
                } else {
                    p { class: "empty", "Nothing here yet" }
                }
            }
            for row in snap.rows.iter().cloned() {
                RowItem { row }
            }
            if screen == Screen::Submissions {
                p { class: "empty", "Sending stays behind the Radar server send gate. This app never contacts a job board." }
                button { class: "btn", disabled: true, "Approve in server gate" }
            }
        }
    }
}

/// Root shell shared by web and desktop. `base_url` is the Radar API
/// origin (default http://127.0.0.1:8000); data comes from the adapter
/// seam in `model` until radar-core is wired in.
#[component]
pub fn RadarApp(base_url: String) -> Element {
    let mut screen = use_signal(|| Screen::Overview);
    let source = MockSource { base_url };
    let current = screen();
    let snap = source.snapshot(current);
    rsx! {
        style { "{CSS}" }
        div { class: "shell",
            nav { class: "sidebar",
                div { class: "brand", span { class: "scope", "()" } " Project Radar" }
                for item in Screen::ALL {
                    button {
                        class: if item == current { "nav-item active" } else { "nav-item" },
                        onclick: move |_| screen.set(item),
                        "{item.label()}"
                    }
                }
                div { class: "side-foot", "radar - mock data" }
            }
            main { class: "main",
                header { class: "header",
                    h1 { "{current.label()}" }
                    p { "{current.subtitle()}" }
                }
                Page { screen: current, snap }
            }
        }
    }
}
