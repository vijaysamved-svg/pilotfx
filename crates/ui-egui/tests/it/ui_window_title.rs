//! The window title the shared app reports (project name, ` *` while modified), which hosts that
//! cannot use `ViewportCommand::Title` (the browser tab) read through `window_title`.

use pilotfx_engine::Session;
use pilotfx_ui_egui::PilotfxApp;
use egui::vec2;
use egui_kittest::Harness;
use serde_json::json;

#[test]
fn the_reported_title_follows_the_open_document() {
    let mut h = Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .with_context_setup(pilotfx_ui_egui::framework::install_headless)
        .build_eframe(|_| PilotfxApp::new(Session::default()));
    h.run_steps(3);
    let clean = h.state().window_title().to_owned();
    assert!(clean.starts_with("PilotFX - ") && !clean.ends_with(" *"), "{clean}");

    h.state_mut().session.execute("comp.new", json!({"name": "Edited", "width": 64, "height": 64, "duration": 1})).unwrap();
    h.run_steps(3);
    let dirty = h.state().window_title().to_owned();
    assert!(dirty.starts_with("PilotFX - ") && dirty.ends_with(" *"), "{dirty}");
}
