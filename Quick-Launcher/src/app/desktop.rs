use super::*;
use crate::background::BgResult;
use crate::icons::icon_worker_shared;
use cpui::{AppControl, Window};
use cpui_desktop::{Acquired, TrayItem, TrayMenu};

impl LauncherApp {
    pub(super) fn init_workers(&mut self, waker: Waker) {
        if self.workers_ready {
            return;
        }
        self.workers_ready = true;
        self.worker_waker = Some(waker.clone());
        if let Some(rx) = self.icon_job_rx.take() {
            let cache_dir = self.icons.cache_dir().to_path_buf();
            // Shell icon extraction is serialized to keep COM and Explorer's icon cache
            // deterministic; the UI never waits for it because jobs and results are async.
            let workers = 1;
            for index in 0..workers {
                let jobs = rx.clone();
                let results = self.icon_result_tx.clone();
                let waker = waker.clone();
                let dir = cache_dir.clone();
                let _ = std::thread::Builder::new()
                    .name(format!("ql-icon-{index}"))
                    .spawn(move || icon_worker_shared(jobs, results, dir, waker));
            }
        }
        if let Some(rx) = self.bg_job_rx.take() {
            let results = self.bg_result_tx.clone();
            let waker = waker.clone();
            let _ = std::thread::Builder::new()
                .name("ql-background".into())
                .spawn(move || {
                    while let Ok(mut job) = rx.recv() {
                        while let Ok(newer) = rx.try_recv() {
                            job = newer;
                        }
                        let key = job.key();
                        let result = crate::background::render_background(&job);
                        if results
                            .send(BgResult {
                                revision: job.revision,
                                key,
                                result,
                            })
                            .is_err()
                        {
                            break;
                        }
                        waker.wake();
                    }
                });
        }
    }

    pub(super) fn setup_desktop_integration(&mut self, waker: &Waker) {
        if self.tray.is_none() {
            match Tray::new(APP_ID, &self.app_icon) {
                Ok(tray) => {
                    tray.wake_with(waker.clone());
                    tray.set_tooltip("Quick-Launcher");
                    tray.set_menu(&tray_menu(self.lang));
                    self.tray_lang = Some(self.lang);
                    self.tray = Some(tray);
                }
                Err(e) => eprintln!("tray unavailable: {e}"),
            }
        }
        if self.shortcuts.is_none() {
            match GlobalShortcuts::new(APP_ID) {
                Ok(shortcuts) => {
                    shortcuts.wake_with(waker.clone());
                    let saved = self.state.settings.toggle_hotkey.trim().to_ascii_lowercase();
                    if !saved.is_empty() {
                        match parse_hotkey(&saved) {
                            Some(shortcut) => {
                                if let Err(e) =
                                    shortcuts.register(shortcut, "Toggle Quick-Launcher")
                                {
                                    self.toast_error(format!(
                                        "{}: {e}",
                                        t(self.lang, "toast.hotkeyFailed")
                                    ));
                                } else {
                                    self.active_hotkey = Some(shortcut);
                                }
                            }
                            None => {
                                self.toast_error(format!(
                                    "{}: {saved}",
                                    t(self.lang, "toast.hotkeyFailed")
                                ));
                            }
                        }
                    }
                    self.shortcuts = Some(shortcuts);
                }
                Err(e) => eprintln!("global shortcuts unavailable: {e}"),
            }
        }
        if self.applied_always_on_top.is_none() {
            self.applied_always_on_top = Some(self.state.settings.always_on_top);
        }
    }

    pub(super) fn open_main(&mut self, app: &mut AppControl<'_>, token: Option<String>) {
        app.open_window(Window::MAIN, self.window_options());
        if let Some(token) = token {
            app.focus_window_with_token(Window::MAIN, Some(token.as_str()));
        } else if !self.state.settings.hide_on_startup {
            app.focus_window(Window::MAIN);
        }
    }

    pub(super) fn show_main(&mut self, app: &mut AppControl<'_>, token: Option<String>) {
        if app.windows().contains(&Window::MAIN) {
            app.show_window(Window::MAIN);
            if let Some(token) = token {
                app.focus_window_with_token(Window::MAIN, Some(token.as_str()));
            } else {
                app.focus_window(Window::MAIN);
            }
        } else {
            let options = self.window_options().visible(true);
            app.open_window(Window::MAIN, options);
            if let Some(token) = token {
                app.focus_window_with_token(Window::MAIN, Some(token.as_str()));
            }
        }
    }

    pub(super) fn toggle_main(&mut self, app: &mut AppControl<'_>) {
        if app.windows().contains(&Window::MAIN) {
            let visible = app.is_window_visible(Window::MAIN);
            let minimized = app.is_window_minimized(Window::MAIN);
            if visible && !minimized {
                app.hide_window(Window::MAIN);
            } else {
                app.show_window(Window::MAIN);
                app.focus_window(Window::MAIN);
            }
        } else {
            self.show_main(app, None);
        }
    }

}

pub(super) fn tray_menu(lang: Lang) -> TrayMenu {
    TrayMenu::new()
        .item(TrayItem::new("show", t(lang, "tray.show")))
        .separator()
        .item(TrayItem::new("exit", t(lang, "tray.exit")))
}

pub(super) fn parse_hotkey(value: &str) -> Option<Shortcut> {
    let mut normalized = value.trim().to_ascii_lowercase().replace('+', "-");
    normalized = normalized
        .replace("commandorcontrol", "ctrl")
        .replace("control", "ctrl")
        .replace("option", "alt");
    let normalized = normalized.trim_matches('-');
    if normalized.is_empty() {
        return None;
    }
    Shortcut::parse(normalized)
}

pub fn create_instance() -> Option<SingleInstance> {
    match SingleInstance::acquire(APP_ID) {
        Ok(Acquired::Held(instance)) => Some(instance),
        Ok(Acquired::Forwarded) => None,
        Err(error) => {
            eprintln!("single-instance unavailable: {error}");
            // Continue without the guarantee; the tray and hotkey still work for this process.
            match SingleInstance::acquire(&format!("{APP_ID}.instance-{}", std::process::id())) {
                Ok(Acquired::Held(instance)) => Some(instance),
                _ => None,
            }
        }
    }
}
