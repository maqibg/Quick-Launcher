use super::{add_entry_to_active, dialog_buttons, field, AppDraft, NewScriptDraft, NewUrlDraft, RenameGroupDraft};
use crate::app::{LauncherApp, DIALOG_EDITOR, DIALOG_NEW_SCRIPT, DIALOG_NEW_URL, DIALOG_RENAME};
use crate::i18n::t;
use crate::model::{builtin_id, entry_kind, non_empty, url_target, AppEntry, EntryKind, URL_PREFIX};
use crate::theme::Colors;
use cpui::{Style, Ui};

pub(super) fn show_app_editor(
    app: &mut LauncherApp,
    ui: &mut Ui<'_>,
    colors: Colors,
    draft: &mut AppDraft,
) -> bool {
    let lang = app.lang;
    let kind = entry_kind(&draft.path);
    let is_desktop = kind == EntryKind::Desktop;
    let is_url = kind == EntryKind::Url;
    let is_script = kind == EntryKind::Script;
    let is_builtin = kind == EntryKind::Builtin;
    let supports_admin = matches!(kind, EntryKind::Desktop | EntryKind::Script);
    let mut url_value = url_target(&draft.path).to_string();
    let builtin_id_value = builtin_id(&draft.path).unwrap_or("").to_string();
    let mut close = false;
    let mut save = false;
    let mut can_save = !draft.name.trim().is_empty()
        && if is_script {
            !draft.content.trim().is_empty()
        } else if is_builtin {
            true
        } else if is_url {
            !url_value.trim().is_empty()
        } else {
            !draft.path.trim().is_empty()
        };
    let _ = ui
        .dialog(DIALOG_EDITOR)
        .title(t(lang, "editor.title"))
        .children(|ui| {
            ui.container(Style::column().w_fill().gap(12)).children(|ui| {
                field(ui, colors, t(lang, "editor.name"), |ui| {
                    ui.text_input(&mut draft.name).w_fill();
                });
                if is_desktop || is_url {
                    let heading = if is_url {
                        t(lang, "createUrl.target")
                    } else {
                        t(lang, "editor.path")
                    };
                    field(ui, colors, heading, |ui| {
                        if is_url {
                            ui.text_input(&mut url_value).w_fill();
                        } else {
                            ui.text_input(&mut draft.path).w_fill();
                        }
                    });
                }
                if is_desktop {
                    field(ui, colors, t(lang, "editor.args"), |ui| {
                        ui.text_input(&mut draft.args)
                            .w_fill()
                            .placeholder(t(lang, "editor.argsPlaceholder"));
                    });
                }
                if is_script {
                    field(ui, colors, t(lang, "createScript.content"), |ui| {
                        ui.text_input(&mut draft.content)
                            .multiline(13)
                            .mono()
                            .w_fill();
                    });
                }
                if !is_desktop {
                    field(ui, colors, t(lang, "createUrl.keywords"), |ui| {
                        ui.text_input(&mut draft.keywords).w_fill();
                    });
                    field(ui, colors, t(lang, "createUrl.note"), |ui| {
                        ui.text_input(&mut draft.note).multiline(3).w_fill();
                    });
                }
                if is_builtin {
                    ui.text(format!("内置项目：{builtin_id_value}"))
                        .text_color(colors.text_muted)
                        .text_size(12.0);
                }
                ui.checkbox(&mut draft.run_as_admin, t(lang, "editor.runAsAdmin"))
                    .disabled(!supports_admin);
                if !supports_admin {
                    ui.text(t(lang, "editor.runAsAdminUnsupported"))
                        .text_color(colors.text_muted)
                        .text_size(11.5);
                }
                can_save = !draft.name.trim().is_empty()
                    && if is_script {
                        !draft.content.trim().is_empty()
                    } else if is_builtin {
                        true
                    } else if is_url {
                        !url_value.trim().is_empty()
                    } else {
                        !draft.path.trim().is_empty()
                    };
                dialog_buttons(ui, lang, can_save, &mut close, &mut save);
            });
        });
    if ui.dialog_dismissed(DIALOG_EDITOR) {
        return false;
    }
    if close {
        ui.close_dialog(DIALOG_EDITOR);
    }
    if !save {
        return !close;
    }
    if is_url {
        draft.path = format!("{URL_PREFIX}{}", url_value.trim());
    }
    let Some((gi, ai)) = app.state.app_location(&draft.entry_id) else {
        return false;
    };
    let old_path = app.state.groups[gi].apps[ai].path.clone();
    let new_path = draft.path.trim().to_string();
    {
        let entry = &mut app.state.groups[gi].apps[ai];
        let name = draft.name.trim();
        if !name.is_empty() {
            entry.name = name.to_string();
        }
        if !new_path.is_empty() {
            entry.path = new_path.clone();
        }
        entry.args = non_empty(draft.args.clone());
        entry.keywords = non_empty(draft.keywords.clone());
        entry.note = non_empty(draft.note.clone());
        entry.content = non_empty(draft.content.clone());
        entry.run_as_admin = supports_admin && draft.run_as_admin;
    }
    if old_path != new_path {
        app.invalid_ids.remove(&draft.entry_id);
    }
    app.state_revision = app.state_revision.wrapping_add(1);
    app.structure_changed();
    ui.request_repaint();
    false
}

pub(super) fn show_new_url(
    app: &mut LauncherApp,
    ui: &mut Ui<'_>,
    colors: Colors,
    draft: &mut NewUrlDraft,
) -> bool {
    let lang = app.lang;
    let mut close = false;
    let mut save = false;
    let _ = ui
        .dialog(DIALOG_NEW_URL)
        .title(t(lang, "createUrl.title"))
        .children(|ui| {
            ui.container(Style::column().w_fill().gap(12)).children(|ui| {
                field(ui, colors, t(lang, "editor.name"), |ui| {
                    ui.text_input(&mut draft.name).w_fill();
                });
                field(ui, colors, t(lang, "createUrl.target"), |ui| {
                    ui.text_input(&mut draft.target)
                        .w_fill()
                        .placeholder(t(lang, "createUrl.targetPlaceholder"));
                });
                field(ui, colors, t(lang, "createUrl.keywords"), |ui| {
                    ui.text_input(&mut draft.keywords).w_fill();
                });
                field(ui, colors, t(lang, "createUrl.note"), |ui| {
                    ui.text_input(&mut draft.note).multiline(4).w_fill();
                });
                let can_save =
                    !draft.name.trim().is_empty() && !draft.target.trim().is_empty();
                dialog_buttons(ui, lang, can_save, &mut close, &mut save);
            });
        });
    if ui.dialog_dismissed(DIALOG_NEW_URL) {
        return false;
    }
    if close {
        ui.close_dialog(DIALOG_NEW_URL);
    }
    if !save {
        return !close;
    }
    let entry = AppEntry::new_url(
        draft.name.trim().to_string(),
        draft.target.trim().to_string(),
        draft.keywords.clone(),
        draft.note.clone(),
    );
    add_entry_to_active(app, entry);
    ui.request_repaint();
    false
}

pub(super) fn show_new_script(
    app: &mut LauncherApp,
    ui: &mut Ui<'_>,
    colors: Colors,
    draft: &mut NewScriptDraft,
) -> bool {
    let lang = app.lang;
    let mut close = false;
    let mut save = false;
    let _ = ui
        .dialog(DIALOG_NEW_SCRIPT)
        .title(t(lang, "createScript.title"))
        .children(|ui| {
            ui.container(Style::column().w_fill().gap(12)).children(|ui| {
                field(ui, colors, t(lang, "editor.name"), |ui| {
                    ui.text_input(&mut draft.name).w_fill();
                });
                field(ui, colors, t(lang, "createUrl.keywords"), |ui| {
                    ui.text_input(&mut draft.keywords).w_fill();
                });
                field(ui, colors, t(lang, "createUrl.note"), |ui| {
                    ui.text_input(&mut draft.note).w_fill();
                });
                field(ui, colors, t(lang, "createScript.content"), |ui| {
                    ui.text_input(&mut draft.content)
                        .multiline(13)
                        .mono()
                        .w_fill();
                });
                let can_save =
                    !draft.name.trim().is_empty() && !draft.content.trim().is_empty();
                dialog_buttons(ui, lang, can_save, &mut close, &mut save);
            });
        });
    if ui.dialog_dismissed(DIALOG_NEW_SCRIPT) {
        return false;
    }
    if close {
        ui.close_dialog(DIALOG_NEW_SCRIPT);
    }
    if !save {
        return !close;
    }
    let entry = AppEntry::new_script(
        draft.name.trim().to_string(),
        draft.content.clone(),
        draft.keywords.clone(),
        draft.note.clone(),
    );
    add_entry_to_active(app, entry);
    ui.request_repaint();
    false
}

pub(super) fn show_rename_group(
    app: &mut LauncherApp,
    ui: &mut Ui<'_>,
    colors: Colors,
    draft: &mut RenameGroupDraft,
) -> bool {
    let lang = app.lang;
    let mut close = false;
    let mut save = false;
    let _ = ui
        .dialog(DIALOG_RENAME)
        .title(t(lang, "rename.title"))
        .children(|ui| {
            ui.container(Style::column().w_fill().gap(12)).children(|ui| {
                field(ui, colors, t(lang, "rename.groupName"), |ui| {
                    ui.text_input(&mut draft.name).w_fill().autofocus();
                });
                dialog_buttons(
                    ui,
                    lang,
                    !draft.name.trim().is_empty(),
                    &mut close,
                    &mut save,
                );
            });
        });
    if ui.dialog_dismissed(DIALOG_RENAME) {
        return false;
    }
    if close {
        ui.close_dialog(DIALOG_RENAME);
    }
    if !save {
        return !close;
    }
    if let Some(group) = app
        .state
        .groups
        .iter_mut()
        .find(|g| g.id == draft.group_id)
    {
        let name = draft.name.trim();
        if !name.is_empty() {
            group.name = name.to_string();
            app.structure_changed();
            ui.request_repaint();
        }
    }
    false
}
