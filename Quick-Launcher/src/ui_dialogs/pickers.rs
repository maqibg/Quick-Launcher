use super::{add_entry_to_active, toast_added, UwpDraft};
use crate::app::{LauncherApp, DIALOG_BUILTIN, DIALOG_UWP};
use crate::builtins::{BuiltinItem, BUILTIN_ITEMS};
use crate::i18n::t;
use crate::model::AppEntry;
use crate::theme::Colors;
use crate::ui_home::icon_tile;
use cpui::{CursorIcon, Scrollbar, Style, Ui};

pub(super) fn show_builtin(
    app: &mut LauncherApp,
    ui: &mut Ui<'_>,
    colors: Colors,
    search: &mut String,
) -> bool {
    let lang = app.lang;
    let icons = &mut app.icons;
    let icon_jobs = app.icon_jobs.as_ref();
    let frame = app.frame;
    let mut chosen: Option<&'static BuiltinItem> = None;
    let mut close_clicked = false;
    let _ = ui
        .dialog(DIALOG_BUILTIN)
        .title(t(lang, "builtin.title"))
        .children(|ui| {
            ui.container(Style::column().w_fill().gap(10)).children(|ui| {
                ui.text_input(search)
                    .w_fill()
                    .placeholder(t(lang, "builtin.searchPlaceholder"));
                let needle = search.trim().to_lowercase();
                let filtered: Vec<&'static BuiltinItem> = BUILTIN_ITEMS
                    .iter()
                    .filter(|item| {
                        needle.is_empty()
                            || format!("{} {}", item.name, item.description)
                                .to_lowercase()
                                .contains(&needle)
                    })
                    .collect();
                if filtered.is_empty() {
                    ui.text(t(lang, "empty.noResults"))
                        .text_color(colors.text_muted)
                        .text_size(13.0);
                } else {
                    ui.scroll()
                        .w_fill()
                        .h(360)
                        .scrollbar(Scrollbar::Auto)
                        .p(2)
                        .children(|ui| {
                            ui.grid(220.0).w_fill().gap(8).children(|ui| {
                                for item in &filtered {
                                    let base = Style::row()
                                        .w_fill()
                                        .h(64)
                                        .p(8)
                                        .gap(10)
                                        .items_center()
                                        .rounded(10)
                                        .border(1, colors.border_soft)
                                        .bg(colors.input);
                                    ui.key(item.id, |ui| {
                                        let (_, response) = ui
                                            .container(base)
                                            .hover(move |s| {
                                                s.bg(colors.hover).border(1, colors.accent)
                                            })
                                            .children_with_response(|ui| {
                                                let fake = AppEntry {
                                                    name: item.name.to_string(),
                                                    path: format!("builtin:{}", item.id),
                                                    ..AppEntry::default()
                                                };
                                                icon_tile(
                                                    ui,
                                                    &fake,
                                                    false,
                                                    40.0,
                                                    colors,
                                                    icons,
                                                    icon_jobs,
                                                    frame,
                                                    1.0,
                                                );
                                                ui.column()
                                                    .w_fill()
                                                    .gap(2)
                                                    .children(|ui| {
                                                        ui.text(item.name)
                                                            .text_color(colors.text)
                                                            .text_size(12.5)
                                                            .font_semibold()
                                                            .truncate()
                                                            .w_fill();
                                                        ui.text(item.description)
                                                            .text_color(colors.text_muted)
                                                            .text_size(11.0)
                                                            .truncate()
                                                            .w_fill();
                                                    });
                                            });
                                        if response.hovered() {
                                            ui.set_cursor(CursorIcon::Pointer);
                                        }
                                        if response.clicked() {
                                            chosen = Some(item);
                                        }
                                    });
                                }
                            });
                        });
                }
                ui.row().w_fill().justify_end().children(|ui| {
                    if ui.button(t(lang, "common.close")).primary().clicked() {
                        close_clicked = true;
                    }
                });
            });
        });
    if ui.dialog_dismissed(DIALOG_BUILTIN) {
        return false;
    }
    if close_clicked {
        ui.close_dialog(DIALOG_BUILTIN);
        return false;
    }
    if let Some(item) = chosen {
        let entry = AppEntry::new_builtin(
            item.name.to_string(),
            item.id,
            item.description.to_string(),
        );
        add_entry_to_active(app, entry);
        ui.close_dialog(DIALOG_BUILTIN);
        ui.request_repaint();
        return false;
    }
    // The close button shares the primary style with save dialogs; detect it through the
    // dialog's own dismissal path (Escape/scrim) or the explicit button below.
    true
}

pub(super) fn show_uwp(
    app: &mut LauncherApp,
    ui: &mut Ui<'_>,
    colors: Colors,
    draft: &mut UwpDraft,
) -> bool {
    let lang = app.lang;
    let loading = app.uwp_loading;
    let cache = app.uwp_cache.as_ref();
    let mut chosen: Option<(String, String)> = None;
    let mut close_clicked = false;
    let _ = ui
        .dialog(DIALOG_UWP)
        .title(t(lang, "addUwp.title"))
        .children(|ui| {
            ui.container(Style::column().w_fill().gap(10)).children(|ui| {
                ui.text_input(&mut draft.search)
                    .w_fill()
                    .autofocus()
                    .placeholder(t(lang, "addUwp.searchPlaceholder"));
                if loading {
                    ui.row().gap(8).items_center().children(|ui| {
                        ui.spinner();
                        ui.text(t(lang, "addUwp.loading"))
                            .text_color(colors.text_muted)
                            .text_size(12.5);
                    });
                } else if let Some(apps) = cache {
                    let needle = draft.search.trim().to_lowercase();
                    let filtered: Vec<_> = apps
                        .iter()
                        .filter(|item| {
                            needle.is_empty()
                                || item.name.to_lowercase().contains(&needle)
                                || item.app_id.to_lowercase().contains(&needle)
                        })
                        .collect();
                    if filtered.is_empty() {
                        ui.text(t(lang, "addUwp.noResults"))
                            .text_color(colors.text_muted)
                            .text_size(13.0);
                    } else {
                        ui.scroll()
                            .w_fill()
                            .h(400)
                            .scrollbar(Scrollbar::Auto)
                            .gap(4)
                            .children(|ui| {
                                for item in filtered {
                                    let text = format!("{}   {}", item.name, item.app_id);
                                    if ui
                                        .button(text)
                                        .ghost()
                                        .w_fill()
                                        .clicked()
                                    {
                                        chosen =
                                            Some((item.name.clone(), item.app_id.clone()));
                                    }
                                }
                            });
                    }
                } else {
                    ui.row().gap(8).items_center().children(|ui| {
                        ui.spinner();
                        ui.text(t(lang, "addUwp.loading"))
                            .text_color(colors.text_muted)
                            .text_size(12.5);
                    });
                }
                ui.row().w_fill().justify_end().children(|ui| {
                    if ui.button(t(lang, "common.close")).clicked() {
                        close_clicked = true;
                    }
                });
            });
        });
    if ui.dialog_dismissed(DIALOG_UWP) {
        return false;
    }
    if close_clicked {
        ui.close_dialog(DIALOG_UWP);
        return false;
    }
    if let Some((name, app_id)) = chosen {
        let target = app.current_target_group_id();
        if let Some(group) = app.state.groups.iter_mut().find(|g| g.id == target) {
            let path = format!("uwp:{app_id}");
            if !group.apps.iter().any(|a| a.path == path) {
                group.apps.insert(0, AppEntry::new_uwp(name, &app_id));
                app.structure_changed();
                toast_added(app, 1);
            }
        }
        ui.close_dialog(DIALOG_UWP);
        ui.request_repaint();
        return false;
    }
    true
}
