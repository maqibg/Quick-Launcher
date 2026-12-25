use crate::app::LauncherApp;
use crate::i18n::{t, Lang};
use crate::model::AppEntry;
use crate::theme::Colors;
use cpui::Ui;

mod editors;
mod pickers;
mod settings;
mod settings_controls;

use editors::{show_app_editor, show_new_script, show_new_url, show_rename_group};
use pickers::{show_builtin, show_uwp};
use settings::show_settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SettingsTab {
    Appearance,
    Layout,
    Behavior,
    Hotkey,
}

#[derive(Clone, Debug)]
pub(crate) struct AppDraft {
    pub entry_id: String,
    pub name: String,
    pub path: String,
    pub args: String,
    pub run_as_admin: bool,
    pub keywords: String,
    pub note: String,
    pub content: String,
}

impl AppDraft {
    pub fn from_entry(entry: &AppEntry) -> Self {
        Self {
            entry_id: entry.id.clone(),
            name: entry.name.clone(),
            path: entry.path.clone(),
            args: entry.args.clone().unwrap_or_default(),
            run_as_admin: entry.run_as_admin,
            keywords: entry.keywords.clone().unwrap_or_default(),
            note: entry.note.clone().unwrap_or_default(),
            content: entry.content.clone().unwrap_or_default(),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct NewUrlDraft {
    pub name: String,
    pub target: String,
    pub keywords: String,
    pub note: String,
}

impl Default for NewUrlDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            target: "https://".into(),
            keywords: String::new(),
            note: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct NewScriptDraft {
    pub name: String,
    pub keywords: String,
    pub note: String,
    pub content: String,
}

impl Default for NewScriptDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            keywords: String::new(),
            note: String::new(),
            content: "# PowerShell script\n\n".into(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct UwpDraft {
    pub search: String,
}

#[derive(Clone, Debug)]
pub(crate) struct RenameGroupDraft {
    pub group_id: String,
    pub name: String,
}

pub(crate) enum Dialog {
    AppEditor(AppDraft),
    NewUrl(NewUrlDraft),
    NewScript(NewScriptDraft),
    Builtin { search: String },
    Uwp(UwpDraft),
    RenameGroup(RenameGroupDraft),
    Settings,
}

pub(crate) fn show_dialogs(app: &mut LauncherApp, ui: &mut Ui<'_>, colors: &Colors) {
    let Some(mut dialog) = app.dialog.take() else {
        return;
    };
    let keep = match &mut dialog {
        Dialog::AppEditor(draft) => show_app_editor(app, ui, *colors, draft),
        Dialog::NewUrl(draft) => show_new_url(app, ui, *colors, draft),
        Dialog::NewScript(draft) => show_new_script(app, ui, *colors, draft),
        Dialog::Builtin { search } => show_builtin(app, ui, *colors, search),
        Dialog::Uwp(draft) => show_uwp(app, ui, *colors, draft),
        Dialog::RenameGroup(draft) => show_rename_group(app, ui, *colors, draft),
        Dialog::Settings => show_settings(app, ui, *colors),
    };
    if keep {
        app.dialog = Some(dialog);
    }
}

fn label(ui: &mut Ui<'_>, colors: Colors, text: &str) {
    ui.text(text)
        .text_color(colors.text)
        .text_size(12.0)
        .font_medium();
}

fn field(
    ui: &mut Ui<'_>,
    colors: Colors,
    text: &str,
    add: impl FnOnce(&mut Ui<'_>),
) {
    ui.column().w_fill().gap(5).children(|ui| {
        label(ui, colors, text);
        add(ui);
    });
}

fn dialog_buttons(
    ui: &mut Ui<'_>,
    lang: Lang,
    can_save: bool,
    close: &mut bool,
    save: &mut bool,
) {
    ui.row().w_fill().justify_end().gap(8).children(|ui| {
        if ui.button(t(lang, "common.cancel")).clicked() {
            *close = true;
        }
        if ui
            .button(t(lang, "common.save"))
            .primary()
            .disabled(!can_save)
            .clicked()
        {
            *save = true;
            *close = true;
        }
    });
}

fn toast_added(app: &mut LauncherApp, count: usize) {
    app.toast_success(if app.lang.is_zh() {
        format!("已添加 {count} 个项目")
    } else {
        format!("Added {count} item(s)")
    });
}

fn add_entry_to_active(app: &mut LauncherApp, entry: AppEntry) {
    let target = app.current_target_group_id();
    if let Some(group) = app.state.groups.iter_mut().find(|g| g.id == target) {
        group.apps.insert(0, entry);
        app.structure_changed();
        toast_added(app, 1);
    }
}
