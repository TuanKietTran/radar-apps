//! Generate shell types (Swift/Java/TypeScript) from the Crux app.
//! Usage: cargo run -p radar-core --features typegen --bin typegen -- [out-dir]
use crux_core::typegen::TypeGen;
use radar_core::{Event, RadarApp, Screen};

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "generated".into());
    let root = std::path::Path::new(&out);
    let mut typegen = TypeGen::new();
    typegen
        .register_type_with_samples(vec![
            Event::Navigate(Screen::Overview),
            Event::Navigate(Screen::Opportunities),
            Event::Navigate(Screen::Matches),
            Event::Navigate(Screen::Proposals),
            Event::Navigate(Screen::Submissions),
            Event::Navigate(Screen::Settings),
            Event::Refresh,
            Event::SetServerUrl(String::new()),
            Event::SetHasToken(false),
        ])
        .expect("register event samples");
    typegen.register_app::<RadarApp>().expect("register app");
    typegen
        .swift("SharedTypes", root.join("swift"))
        .expect("swift typegen");
    typegen
        .java("cloud.mashallow.radar.shared_types", root.join("java"))
        .expect("java typegen");
    typegen
        .typescript("shared_types", root.join("typescript"))
        .expect("typescript typegen");
    println!("types written to {out}");
}
