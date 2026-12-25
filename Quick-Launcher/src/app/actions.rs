use super::*;
use crate::i18n::t;
use crate::platform;
use crate::ui_dialogs::{AppDraft, Dialog, NewScriptDraft, NewUrlDraft, RenameGroupDraft, UwpDraft};
use cpui::Ui;

impl LauncherApp {
    pub(super) fn apply_actions(&mut self, ui: &mut Ui<'_>, actions: Vec<Action>) {
        for action in actions {
            match action {
                Action::SelectGroup(id) => {
                    if id == INVALID_GROUP_ID {
                        if !self.invalid_ids.is_empty() {
                            self.state.active_group_id = id;
                        }
                    } else if self.state.groups.iter().any(|g| g.id == id) {
                        self.state.active_group_id = id.clone();
                        self.last_real_group_id = id;
                    }
                    self.selected.clear();
                    self.last_clicked = None;
                    self.mark_dirty();
                }
                Action::AppClick {
                    app_id,
                    toggle,
                    range,
                } => {
                    if toggle {
                        if !self.selected.remove(&app_id) {
                            self.selected.insert(app_id.clone());
                        }
                        self.last_clicked = Some(app_id);
                    } else if range {
                        let ids: Vec<String> =
                            self.view.items.iter().map(|item| item.app.id.clone()).collect();
                        let last_idx = self
                            .last_clicked
                            .as_ref()
                            .and_then(|id| ids.iter().position(|x| x == id))
                            .unwrap_or(0);
                        let current_idx = ids.iter().position(|x| x == &app_id).unwrap_or(0);
                        let from = last_idx.min(current_idx);
                        let to = last_idx.max(current_idx);
                        for id in &ids[from..=to] {
                            self.selected.insert(id.clone());
                        }
                    } else {
                        self.selected.clear();
                        self.last_clicked = Some(app_id.clone());
                        self.launch_app(&app_id, None, ui);
                    }
                }
                Action::Launch { app_id, admin } => {
                    self.launch_app(&app_id, admin, ui);
                }
                Action::OpenEditor(app_id) => {
                    if let Some(entry) = self.find_app(&app_id).cloned() {
                        self.dialog = Some(Dialog::AppEditor(AppDraft::from_entry(&entry)));
                        ui.open_dialog(DIALOG_EDITOR);
                    }
                }
                Action::RemoveApp(app_id) => {
                    self.remove_app(&app_id);
                }
                Action::MoveAppTo {
                    app_id,
                    target_group,
                } => {
                    self.move_app_to_group(&app_id, &target_group);
                }
                Action::CopyAppTo {
                    app_id,
                    target_group,
                } => {
                    self.copy_app_to_group(&app_id, &target_group);
                }
                Action::RemoveSelected => self.remove_selected(),
                Action::MoveSelectedTo(target) => self.move_selected_to(&target),
                Action::ClearSelection => {
                    self.selected.clear();
                    self.last_clicked = None;
                }
                Action::AddGroup => self.add_group(),
                Action::RenameGroup(group_id) => {
                    if let Some(group) = self.state.groups.iter().find(|g| g.id == group_id) {
                        self.dialog = Some(Dialog::RenameGroup(RenameGroupDraft {
                            group_id,
                            name: group.name.clone(),
                        }));
                        ui.open_dialog(DIALOG_RENAME);
                    }
                }
                Action::RemoveGroup(group_id) => self.remove_group(&group_id),
                Action::OpenNewUrl => {
                    self.dialog = Some(Dialog::NewUrl(NewUrlDraft::default()));
                    ui.open_dialog(DIALOG_NEW_URL);
                }
                Action::OpenNewScript => {
                    self.dialog = Some(Dialog::NewScript(NewScriptDraft::default()));
                    ui.open_dialog(DIALOG_NEW_SCRIPT);
                }
                Action::OpenBuiltin => {
                    self.dialog = Some(Dialog::Builtin { search: String::new() });
                    ui.open_dialog(DIALOG_BUILTIN);
                }
                Action::OpenUwp => {
                    self.dialog = Some(Dialog::Uwp(UwpDraft::default()));
                    ui.open_dialog(DIALOG_UWP);
                    if self.uwp_cache.is_none() {
                        self.start_uwp_load();
                    }
                }
                Action::OpenSettings => {
                    self.settings_tab = SettingsTab::Appearance;
                    self.hotkey_draft = self.state.settings.toggle_hotkey.clone();
                    self.settings_panel_pos = None;
                    self.settings_drag = None;
                    self.dialog = Some(Dialog::Settings);
                    ui.open_dialog(DIALOG_SETTINGS);
                }
                Action::PickApps => {
                    ui.show_file_dialog(
                        "pick-apps",
                        cpui::FileDialog::open_files().title(t(self.lang, "dialog.addApplicationTitle")),
                    );
                }
                Action::Validate => self.validate_all(),
                Action::ReorderApp {
                    app_id,
                    from_group,
                    to_group,
                    raw_index,
                } => {
                    self.reorder_app(&app_id, &from_group, &to_group, raw_index);
                }
                Action::ReorderGroup { group_id, raw_index } => {
                    self.reorder_group(&group_id, raw_index);
                }
                Action::HideWindow => {
                    self.save_now();
                    ui.hide_window();
                }
                Action::OpenWith(app_id) => {
                    if let Some(entry) = self.find_app(&app_id).cloned() {
                        if let Err(error) = platform::open_with_dialog(&entry.path) {
                            self.toast_error(format!(
                                "{}: {error}",
                                t(self.lang, "toast.openWithFailed")
                            ));
                        }
                    }
                }
                Action::OpenFolder(app_id) => {
                    if let Some(entry) = self.find_app(&app_id).cloned() {
                        if let Err(error) = platform::open_app_folder(&entry.path) {
                            self.toast_error(format!(
                                "{}: {error}",
                                t(self.lang, "toast.openFolderFailed")
                            ));
                        }
                    }
                }
                Action::DropFiles {
                    paths,
                    group_id,
                    index,
                } => {
                    let count = platform::add_files_to_group(
                        &mut self.state.groups,
                        &group_id,
                        &paths,
                        index,
                        self.state.settings.use_relative_path,
                    );
                    if count > 0 {
                        self.structure_changed();
                        self.toast_success(if self.lang.is_zh() {
                            format!("已添加 {count} 个项目")
                        } else {
                            format!("Added {count} item(s)")
                        });
                    }
                }
            }
        }
    }
}
