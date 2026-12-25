mod app;
mod background;
mod builtins;
mod i18n;
mod icon;
mod icons;
mod model;
mod platform;
mod storage;
mod theme;
mod ui_dialogs;
mod ui_home;
#[cfg(test)]
mod unit_tests;

fn main() {
    let Some(instance) = app::create_instance() else {
        return;
    };
    let launcher = app::LauncherApp::new(instance);
    let options = launcher.shared_options();
    if let Err(error) = cpui::run_in_background(options, launcher) {
        eprintln!("Quick-Launcher failed: {error}");
    }
}
