//! Shared FFI for Swift/Kotlin shells: serialized Crux bridge over uniffi.
//! Events in as bytes, effect requests out as bytes, view model as bytes.
//! Token handling stays in the shell secure storage; no secrets cross here
//! except inside HTTP effect requests the shell itself authorizes.
use crux_core::{
    bridge::{Bridge, EffectId},
    Core,
};
use radar_core::RadarApp;
use std::sync::Mutex;

uniffi::setup_scaffolding!();

#[derive(uniffi::Object)]
pub struct RadarCoreFfi {
    core: Mutex<Bridge<RadarApp>>,
}

#[uniffi::export]
impl RadarCoreFfi {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            core: Mutex::new(Bridge::new(Core::new())),
        }
    }

    pub fn update(&self, event: Vec<u8>) -> Vec<u8> {
        let mut out = Vec::new();
        let _ = self.core.lock().unwrap().update(&event, &mut out);
        out
    }
    pub fn resolve(&self, id: u32, output: Vec<u8>) -> Vec<u8> {
        let mut out = Vec::new();
        let _ = self
            .core
            .lock()
            .unwrap()
            .resolve(EffectId(id), &output, &mut out);
        out
    }
    pub fn view(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let _ = self.core.lock().unwrap().view(&mut out);
        out
    }
}
impl Default for RadarCoreFfi {
    fn default() -> Self {
        Self::new()
    }
}
