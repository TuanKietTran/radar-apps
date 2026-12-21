use radar_core::{Event, Screen, ViewModel};
use radar_ffi::RadarCoreFfi;

fn view(ffi: &RadarCoreFfi) -> ViewModel {
    bincode::deserialize(&ffi.view()).expect("view bytes deserialize")
}

fn send(ffi: &RadarCoreFfi, event: &Event) -> Vec<u8> {
    ffi.update(bincode::serialize(event).expect("event serializes"))
}

#[test]
fn default_view_is_overview() {
    let ffi = RadarCoreFfi::new();
    let v = view(&ffi);
    assert_eq!(v.screen, Screen::Overview);
    assert!(!v.loading);
    assert_eq!(v.server_url, "http://127.0.0.1:8000");
    assert!(!v.has_token);
}

#[test]
fn navigate_and_settings_round_trip() {
    let ffi = RadarCoreFfi::default();
    let effects = send(&ffi, &Event::Navigate(Screen::Settings));
    assert!(!effects.is_empty(), "render effect expected");
    let v = view(&ffi);
    assert_eq!(v.screen, Screen::Settings);
    assert!(!v.loading);
    send(&ffi, &Event::SetServerUrl("http://host:9000".into()));
    send(&ffi, &Event::SetHasToken(true));
    let v = view(&ffi);
    assert_eq!(v.server_url, "http://host:9000");
    assert!(v.has_token);
}

#[test]
fn garbage_input_does_not_panic() {
    let ffi = RadarCoreFfi::new();
    let _ = ffi.update(vec![0xff, 0xff, 0xff, 0xff]);
    let _ = ffi.resolve(9999, vec![0xff]);
    assert_eq!(view(&ffi).screen, Screen::Overview);
}
