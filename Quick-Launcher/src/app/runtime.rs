use super::*;
use super::desktop::tray_menu;
use crate::theme::compute_colors;
use crate::ui_home::{ui_home, HomeCtx};
use cpui::{App, AppControl, ToastPosition, Ui};
use cpui_desktop::{Event as ShortcutEvent, TrayEvent};

impl LauncherApp {
    fn poll_workers(&mut self) {
        while let Ok(result) = self.icon_results.try_recv() {
            self.icons.complete(result);
        }
        while let Ok(result) = self.bg_results.try_recv() {
            if result.revision == self.bg_rev {
                match result.result {
                    Ok(bitmap) => {
                        self.bg_ready = Some((result.key, bitmap));
                        self.bg_error = None;
                    }
                    Err(error) => {
                        self.bg_error = Some((result.key, error));
                    }
                }
            }
        }
        while let Ok(result) = self.uwp_results.try_recv() {
            self.uwp_loading = false;
            match result {
                Ok(apps) => self.uwp_cache = Some(apps),
                Err(error) => {
                    self.toast_error(format!("{}: {error}", t(self.lang, "toast.uwpFailed")));
                }
            }
        }
    }

    pub(crate) fn start_uwp_load(&mut self) {
        if self.uwp_loading {
            return;
        }
        self.uwp_loading = true;
        let sender = self.uwp_result_tx.clone();
        let Some(waker) = self.worker_waker.clone() else {
            self.uwp_loading = false;
            return;
        };
        let _ = std::thread::Builder::new()
            .name("ql-uwp".into())
            .spawn(move || {
                let result = platform::list_uwp_apps();
                let _ = sender.send(result);
                waker.wake();
            });
    }

    fn apply_theme(&mut self, ui: &mut Ui<'_>) {
        let settings = &self.state.settings;
        let key = ThemeKey {
            theme: settings.theme.clone(),
            font_size: settings.font_size,
            font_color: settings.font_color.clone(),
            language: settings.language.clone(),
        };
        if self.applied_theme.as_ref() == Some(&key) {
            return;
        }
        let (light, dark, _) = build_themes(settings);
        ui.set_themes(light, dark);
        ui.set_appearance(appearance_for(settings));
        if self.applied_title_lang != Some(self.lang) {
            ui.set_title(t(self.lang, "app.title"));
            self.applied_title_lang = Some(self.lang);
        }
        self.applied_theme = Some(key);
    }

    fn handle_file_dialogs(&mut self, ui: &mut Ui<'_>) {
        if let Some(paths) = ui.file_dialog_result("pick-apps") {
            let paths = paths.to_vec();
            self.add_picked_apps(&paths);
        }
        if let Some(paths) = ui.file_dialog_result("pick-bg") {
            if let Some(path) = paths.first().cloned() {
                self.state.settings.custom_background_path =
                    path.to_string_lossy().to_string();
                self.state.settings.custom_background_enabled = true;
                self.mark_dirty();
                ui.request_repaint();
            }
        }
    }

    fn add_picked_apps(&mut self, paths: &[PathBuf]) {
        let target = self.current_target_group_id();
        if target.is_empty() {
            return;
        }
        let count = platform::add_files_to_group(
            &mut self.state.groups,
            &target,
            paths,
            Some(0),
            self.state.settings.use_relative_path,
        );
        if count > 0 {
            self.structure_changed();
            self.toast_success(format!(
                "{}: {count}",
                if self.lang.is_zh() {
                    "已添加项目"
                } else {
                    "Added items"
                }
            ));
        }
    }

    pub(crate) fn current_target_group_id(&self) -> String {
        if self.state.active_group_id != INVALID_GROUP_ID
            && self.state.groups.iter().any(|g| g.id == self.state.active_group_id)
        {
            self.state.active_group_id.clone()
        } else if self.state.groups.iter().any(|g| g.id == self.last_real_group_id) {
            self.last_real_group_id.clone()
        } else {
            self.state
                .groups
                .first()
                .map(|g| g.id.clone())
                .unwrap_or_default()
        }
    }

    pub(crate) fn ensure_active_group(&mut self) {
        if self.state.active_group_id == INVALID_GROUP_ID {
            if self.invalid_ids.is_empty() {
                self.state.active_group_id = self.current_target_group_id();
            }
            return;
        }
        if !self.state.groups.iter().any(|g| g.id == self.state.active_group_id) {
            self.state.active_group_id = self
                .state
                .groups
                .first()
                .map(|g| g.id.clone())
                .unwrap_or_default();
        }
        if self.state.active_group_id != INVALID_GROUP_ID {
            self.last_real_group_id = self.state.active_group_id.clone();
        }
    }

    fn flush_toasts(&mut self, ui: &mut Ui<'_>) {
        while let Some(toast) = self.toasts.pop_front() {
            match toast.kind {
                ToastKind::Info => {
                    ui.toast(toast.text);
                }
                ToastKind::Success => {
                    ui.toast(toast.text).success();
                }
                ToastKind::Error => {
                    ui.toast(toast.text).danger();
                }
            }
        }
    }

}

impl App for LauncherApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.poll_workers();
        self.apply_theme(ui);
        ui.set_toast_position(ToastPosition::BottomCenter);
        self.frame = self.frame.wrapping_add(1);
        self.handle_file_dialogs(ui);

        let colors = compute_colors(&self.state.settings);
        let backdrop = self.pick_backdrop(ui, &colors);

        let mut actions = Vec::new();
        let custom_bg_active = self.state.settings.has_custom_background();
        {
            let view = &mut self.view;
            let mut ctx = HomeCtx {
                state: &mut self.state,
                lang: self.lang,
                colors,
                search: &mut self.search,
                selected: &mut self.selected,
                last_clicked: &mut self.last_clicked,
                invalid_ids: &self.invalid_ids,
                view,
                state_revision: self.state_revision,
                icons: &mut self.icons,
                icon_jobs: self.icon_jobs.as_ref(),
                frame: self.frame,
                actions: &mut actions,
                modal_open: self.dialog.is_some(),
                dpr: ui.scale_factor(),
                custom_bg_active,
                backdrop: &backdrop,
                drop_card: &mut self.drop_card,
                drop_group: &mut self.drop_group,
                drop_end: &mut self.drop_end,
                external_group: &mut self.external_group,
                external_card: &mut self.external_card,
                card_press: &mut self.card_press,
                drop_card_hint: None,
                was_searching: &mut self.was_searching,
            };
            ui_home(ui, &mut ctx);
        }
        let had_actions = !actions.is_empty();
        self.apply_actions(ui, actions);
        if had_actions {
            ui.request_repaint();
        }
        self.ensure_active_group();

        crate::ui_dialogs::show_dialogs(self, ui, &colors);
        self.ensure_active_group();

        self.flush_toasts(ui);
        self.tick_save(ui);
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        self.init_workers(app.waker());
        self.poll_workers();
        let waker = app.waker();
        self.setup_desktop_integration(&waker);

        self.instance.wake_with(waker.clone());
        let tokens: Vec<Option<String>> = self
            .instance
            .activations()
            .map(|activation| activation.activation_token().map(str::to_owned))
            .collect();

        let mut tray_show = false;
        let mut tray_exit = false;
        if let Some(tray) = &self.tray {
            tray.wake_with(waker.clone());
            for event in tray.events() {
                match event {
                    TrayEvent::Clicked => tray_show = true,
                    TrayEvent::Menu(id) if id == "show" => tray_show = true,
                    TrayEvent::Menu(id) if id == "exit" => tray_exit = true,
                    _ => {}
                }
            }
        }
        if tray_exit {
            self.save_now();
            app.quit();
            return;
        }
        if tray_show {
            self.show_main(app, None);
        }
        if self.tray_lang != Some(self.lang) {
            if let Some(tray) = &self.tray {
                tray.set_menu(&tray_menu(self.lang));
            }
            self.tray_lang = Some(self.lang);
        }

        if let Some(shortcuts) = &self.shortcuts {
            shortcuts.wake_with(waker);
            let pressed = shortcuts
                .events()
                .any(|event| matches!(event, ShortcutEvent::Pressed(_)));
            if pressed {
                self.toggle_main(app);
            }
        }

        if !self.started {
            self.started = true;
            self.open_main(app, None);
        } else {
            for token in tokens {
                self.show_main(app, token);
            }
        }
    }
}
