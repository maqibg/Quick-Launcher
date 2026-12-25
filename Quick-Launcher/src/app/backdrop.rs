use super::*;
use crate::background::{relative_texture_size, BgJob, BgKey};
use crate::theme::Colors;
use cpui::{Bitmap, Ui};

impl LauncherApp {
    pub(super) fn pick_backdrop(&mut self, ui: &mut Ui<'_>, colors: &Colors) -> Bitmap {
        let default = if colors.is_dark {
            self.default_dark_bg.clone()
        } else {
            self.default_light_bg.clone()
        };
        let settings = &self.state.settings;
        if !settings.has_custom_background() {
            self.bg_desired = None;
            return default;
        }
        let path = PathBuf::from(settings.custom_background_path.trim());
        if !path.is_file() {
            return default;
        }
        let (w, h) = ui.window_size();
        let dpr = ui.scale_factor();
        let (pw, ph, _, _) = relative_texture_size(w, h, dpr);
        let key = BgKey {
            path: settings.custom_background_path.trim().to_string(),
            width_px: pw,
            height_px: ph,
            blur: settings.custom_background_blur,
            scale_x: settings.custom_background_scale_x,
            scale_y: settings.custom_background_scale_y,
            light: settings.is_light(),
        };
        if let Some((ready_key, bitmap)) = &self.bg_ready {
            if ready_key == &key {
                self.bg_desired = None;
                return bitmap.clone();
            }
        }
        if let Some((err_key, _)) = &self.bg_error {
            if err_key == &key {
                if self.bg_toast_key.as_ref() != Some(&key) {
                    let message = self
                        .bg_error
                        .as_ref()
                        .map(|(_, e)| e.clone())
                        .unwrap_or_default();
                    self.bg_toast_key = Some(key.clone());
                    self.toast_error(format!(
                        "{}: {message}",
                        t(self.lang, "toast.backgroundFailed")
                    ));
                }
                return default;
            }
        }
        let now = Instant::now();
        match &self.bg_desired {
            Some((desired, _)) if desired == &key => {}
            _ => self.bg_desired = Some((key.clone(), now)),
        }
        let due = self
            .bg_desired
            .as_ref()
            .map(|(_, since)| since.elapsed())
            .unwrap_or_default();
        if self.bg_last_requested.as_ref() != Some(&key) && due >= BG_DEBOUNCE {
            self.bg_rev = self.bg_rev.wrapping_add(1);
            let job = BgJob {
                revision: self.bg_rev,
                path,
                width: key.width_px,
                height: key.height_px,
                blur: key.blur,
                scale_x: key.scale_x as f32 / 100.0,
                scale_y: key.scale_y as f32 / 100.0,
                light: key.light,
            };
            if let Some(jobs) = &self.bg_jobs {
                let _ = jobs.send(job);
            }
            self.bg_last_requested = Some(key);
            self.bg_error = None;
        } else if due < BG_DEBOUNCE {
            ui.request_repaint_after(BG_DEBOUNCE - due);
        }
        self.bg_ready
            .as_ref()
            .map(|(_, b)| b.clone())
            .unwrap_or(default)
    }
}
