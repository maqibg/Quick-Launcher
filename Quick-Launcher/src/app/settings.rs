use super::desktop::parse_hotkey;
use super::*;
use crate::i18n::t;
use crate::platform;
use cpui::Ui;

impl LauncherApp {
    pub(crate) fn parse_or_apply_hotkey(&mut self, value: &str) -> bool {
        let normalized = value.trim().to_ascii_lowercase();
        let Some(shortcuts) = &self.shortcuts else {
            self.toast_error(format!(
                "{}: unavailable",
                t(self.lang, "toast.hotkeyFailed")
            ));
            return false;
        };
        if normalized.is_empty() {
            if let Some(old) = self.active_hotkey.take() {
                shortcuts.unregister(old);
            }
            self.state.settings.toggle_hotkey.clear();
            self.hotkey_draft.clear();
            self.mark_dirty();
            self.toast_success(t(self.lang, "toast.hotkeyUpdated").to_string());
            return true;
        }
        let Some(parsed) = parse_hotkey(&normalized) else {
            self.toast_error(format!(
                "{}: {normalized}",
                t(self.lang, "toast.hotkeyFailed")
            ));
            return false;
        };
        if self.active_hotkey == Some(parsed) {
            self.state.settings.toggle_hotkey = normalized;
            self.mark_dirty();
            self.toast_success(t(self.lang, "toast.hotkeyUpdated").to_string());
            return true;
        }
        if let Err(error) = shortcuts.register(parsed, "Toggle Quick-Launcher") {
            self.toast_error(format!(
                "{}: {error}",
                t(self.lang, "toast.hotkeyFailed")
            ));
            return false;
        }
        if let Some(old) = self.active_hotkey.replace(parsed) {
            shortcuts.unregister(old);
        }
        self.state.settings.toggle_hotkey = normalized.clone();
        self.hotkey_draft = normalized;
        self.mark_dirty();
        self.toast_success(t(self.lang, "toast.hotkeyUpdated").to_string());
        true
    }

    pub(crate) fn apply_changed_settings(
        &mut self,
        ui: &mut Ui<'_>,
        old: &crate::model::UiSettings,
    ) {
        let new = self.state.settings.clone();
        if &new == old {
            return;
        }
        self.lang = Lang::from_setting(&new.language);
        if new.always_on_top != old.always_on_top {
            ui.set_always_on_top(new.always_on_top);
            self.applied_always_on_top = Some(new.always_on_top);
        }
        if new.auto_start != old.auto_start {
            if let Err(error) = platform::set_autostart(new.auto_start) {
                self.state.settings.auto_start = old.auto_start;
                ui.set_always_on_top(self.state.settings.always_on_top);
                self.toast_error(format!(
                    "{}: {error}",
                    t(self.lang, "toast.autoStartFailed")
                ));
            }
        }
        if new.font_family != old.font_family {
            self.toast_info(t(self.lang, "settings.font.restart").to_string());
        }
        if new.custom_background_path != old.custom_background_path
            || new.custom_background_blur != old.custom_background_blur
            || new.custom_background_scale_x != old.custom_background_scale_x
            || new.custom_background_scale_y != old.custom_background_scale_y
            || new.custom_background_enabled != old.custom_background_enabled
            || new.theme != old.theme
        {
            self.bg_desired = None;
            self.bg_last_requested = None;
        }
        self.applied_theme = None;
        self.mark_dirty();
        ui.request_repaint();
    }
}
