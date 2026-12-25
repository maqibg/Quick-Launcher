use super::label;
use super::settings_controls::{section_card, slider_reset_row, slider_row, two_buttons};
use crate::app::{LauncherApp, PanelDrag, DIALOG_SETTINGS};
use crate::i18n::t;
use crate::model::icon_scale_max;
use crate::theme::{parse_hex_color, rgba, Colors};
use crate::ui_dialogs::SettingsTab;
use cpui::{CursorIcon, FileDialog, Key, Place, Scrollbar, Style, Ui};

/// The original floating panel keeps its 8 px edge inset and 16 px bottom inset, and never
/// shrinks below 260 px while it is dragged around.
const PANEL_EDGE: f32 = 8.0;
const PANEL_BOTTOM_PAD: f32 = 16.0;
const MIN_PANEL_HEIGHT: f32 = 260.0;

pub(super) fn show_settings(app: &mut LauncherApp, ui: &mut Ui<'_>, colors: Colors) -> bool {
    let old = app.state.settings.clone();
    let lang = app.lang;
    let mut close = false;
    let mut apply_hotkey = false;
    let mut pick_bg = false;
    let bg_preview = app.bg_ready.as_ref().map(|(_, bitmap)| bitmap.clone());
    let applied_hotkey = app.state.settings.toggle_hotkey.clone();
    let settings = &mut app.state.settings;
    let tab = &mut app.settings_tab;
    let hotkey_draft = &mut app.hotkey_draft;

    let (win_w, win_h) = ui.window_size();
    let panel_w = 420.0_f32.min((win_w - 32.0).max(160.0));
    let max_x = (win_w - panel_w - PANEL_EDGE).max(PANEL_EDGE);
    let max_y = (win_h - MIN_PANEL_HEIGHT - PANEL_BOTTOM_PAD).max(PANEL_EDGE);
    let (mut panel_x, mut panel_y) = app.settings_panel_pos.unwrap_or((
        (win_w - panel_w - 14.0).max(PANEL_EDGE),
        58.0_f32.min(max_y),
    ));
    panel_x = panel_x.clamp(PANEL_EDGE, max_x);
    panel_y = panel_y.clamp(PANEL_EDGE, max_y);
    let mut drag = app.settings_drag;
    let pointer = ui.pointer();
    // Follow the pointer before painting this frame. `header.pressed()` only arrives after
    // the panel has been built, so applying the move there left it trailing by one frame.
    if let (Some(held), Some((px, py))) = (drag, pointer) {
        panel_x = (held.origin.0 + px - held.pointer.0).clamp(PANEL_EDGE, max_x);
        panel_y = (held.origin.1 + py - held.pointer.1).clamp(PANEL_EDGE, max_y);
    }
    let panel_h = (win_h - panel_y - PANEL_BOTTOM_PAD).max(MIN_PANEL_HEIGHT);
    // The original backdrop is transparent and only closes the panel when clicked.
    ui.overlay(Place::At(0.0, 0.0)).children(|ui| {
        let (_, outside) = ui
            .container(Style::row().w(win_w).h(win_h))
            .children_with_response(|_| {});
        if outside.clicked() {
            close = true;
        }
    });
    ui.overlay(Place::At(panel_x, panel_y)).children(|ui| {
        ui.container(
            Style::column()
                .w(panel_w)
                .h(panel_h)
                .p(14)
                .gap(10)
                .rounded(16)
                .border(1, colors.border)
                .bg(colors.surface_panel)
                // Same outer shadow as the original `.modal__panel`; it is most visible
                // while the panel is dragged away from the right edge over the content.
                .shadow(
                    80.0,
                    24.0,
                    rgba(0, 0, 0, if colors.is_dark { 0.5 } else { 0.18 }),
                ),
        )
        .children(|ui| {
            let (_, header) = ui
                .container(Style::row().w_fill().px(2).pt(4).pb(8))
                .children_with_response(|ui| {
                    ui.text(t(lang, "settings.title"))
                        .text_color(colors.text)
                        .text_size(13.0)
                        .font_semibold()
                        .letter_spacing(0.2);
                });
            if header.hovered() || header.pressed() {
                ui.set_cursor(CursorIcon::Move);
            }
            if header.pressed() {
                if drag.is_none() {
                    if let Some((px, py)) = pointer {
                        drag = Some(PanelDrag {
                            pointer: (px, py),
                            origin: (panel_x, panel_y),
                        });
                    }
                }
            } else {
                drag = None;
            }
            let tabs = [
                (SettingsTab::Appearance, t(lang, "settings.tabs.appearance")),
                (SettingsTab::Layout, t(lang, "settings.tabs.layout")),
                (SettingsTab::Behavior, t(lang, "settings.tabs.behavior")),
                (SettingsTab::Hotkey, t(lang, "settings.tabs.hotkey")),
            ];
            ui.container(
                Style::row()
                    .w_fill()
                    .p(2)
                    .gap(6)
                    .rounded(12)
                    .border(1, colors.border)
                    .bg(colors.input),
            )
            .children(|ui| {
                for (value, caption) in tabs {
                    let active = *tab == value;
                    let base = Style::row()
                        .w_fill()
                        .h(32)
                        .items_center()
                        .justify_center()
                        .rounded(10)
                        .bg(if active {
                            rgba(86, 135, 255, 0.18)
                        } else {
                            rgba(0, 0, 0, 0.0)
                        });
                    let (_, clickable) = ui
                        .container(base)
                        .hover(move |s| if active { s } else { s.bg(colors.hover) })
                        .children_with_response(|ui| {
                            ui.text(caption)
                                .text_color(colors.text)
                                .text_size(13.0);
                        });
                    if clickable.hovered() {
                        ui.set_cursor(CursorIcon::Pointer);
                    }
                    if clickable.clicked() {
                        *tab = value;
                    }
                }
            });
            ui.scroll()
                .w_fill()
                .fill()
                .gap(12)
                .scrollbar(Scrollbar::Auto)
                .p(2)
                .children(|ui| match *tab {
                    SettingsTab::Appearance => {
                        section_card(ui, colors, t(lang, "settings.language"), |ui| {
                            let options = [
                                (String::from("zh-CN"), "简体中文"),
                                (String::from("en"), "English"),
                            ];
                            ui.select(&mut settings.language, &options).w_fill();
                        });
                        section_card(ui, colors, t(lang, "settings.theme"), |ui| {
                            let options = [
                                (String::from("dark"), t(lang, "settings.theme.dark")),
                                (String::from("light"), t(lang, "settings.theme.light")),
                            ];
                            ui.select(&mut settings.theme, &options).w_fill();
                        });
                        section_card(ui, colors, t(lang, "settings.font"), |ui| {
                            let options = [
                                (String::from("maye"), "Maye Lite"),
                                (String::from("system"), "System"),
                                (String::from("segoe"), "Segoe UI"),
                                (String::from("inter"), "Inter"),
                                (String::from("mono"), "Monospace"),
                            ];
                            ui.select(&mut settings.font_family, &options).w_fill();
                            ui.column().w_fill().gap(5).children(|ui| {
                                label(ui, colors, t(lang, "settings.fontColor"));
                                ui.row().w_fill().gap(8).items_center().children(|ui| {
                                    let swatch_color = parse_hex_color(&settings.font_color)
                                        .unwrap_or(if settings.is_light() {
                                            cpui::Color::hex(0x0b1220)
                                        } else {
                                            cpui::Color::hex(0xe9edf3)
                                        });
                                    ui.container(
                                        Style::row()
                                            .w(64)
                                            .h(34)
                                            .p(4)
                                            .rounded(10)
                                            .border(1, colors.border)
                                            .bg(colors.input),
                                    )
                                    .children(|ui| {
                                        ui.container(
                                            Style::row()
                                                .w_fill()
                                                .h_fill()
                                                .rounded(6)
                                                .bg(swatch_color)
                                                .border(1, rgba(0, 0, 0, 0.25)),
                                        )
                                        .children(|_| {});
                                    });
                                    if ui
                                        .button(t(lang, "settings.fontColorReset"))
                                        .outline()
                                        .clicked()
                                    {
                                        settings.font_color.clear();
                                    }
                                });
                                let shown = if settings.font_color.trim().is_empty() {
                                    if settings.is_light() { "#0b1220" } else { "#e9edf3" }
                                } else {
                                    settings.font_color.trim()
                                };
                                ui.text(shown)
                                    .text_color(colors.text.alpha(0.75))
                                    .text_size(12.0);
                            });
                            slider_row(
                                ui,
                                colors,
                                t(lang, "settings.fontSize"),
                                &mut settings.font_size,
                                10..=22,
                                "px",
                            );
                        });
                        let reset_label = t(lang, "common.reset");
                        slider_reset_row(
                            ui,
                            colors,
                            t(lang, "settings.maskOpacity.card"),
                            &mut settings.card_mask_opacity,
                            0..=200,
                            "%",
                            100,
                            reset_label,
                        );
                        slider_reset_row(
                            ui,
                            colors,
                            t(lang, "settings.maskOpacity.control"),
                            &mut settings.control_mask_opacity,
                            0..=200,
                            "%",
                            100,
                            reset_label,
                        );
                        section_card(ui, colors, t(lang, "settings.background.enable"), |ui| {
                            ui.switch(
                                &mut settings.custom_background_enabled,
                                t(lang, "settings.background.enable"),
                            );
                            if let Some(preview) = &bg_preview {
                                ui.container(
                                    Style::row()
                                        .w_fill()
                                        .h(112)
                                        .rounded(10)
                                        .overflow_hidden()
                                        .bg(colors.empty),
                                )
                                .children(|ui| {
                                    ui.image(preview).size(300.0, 112.0).alt("");
                                });
                            }
                            ui.column().w_fill().gap(3).children(|ui| {
                                label(ui, colors, t(lang, "settings.background.path"));
                                if settings.custom_background_path.trim().is_empty() {
                                    ui.text(t(lang, "settings.background.none"))
                                        .text_color(colors.text_muted)
                                        .text_size(12.0);
                                } else {
                                    ui.text(settings.custom_background_path.clone())
                                        .text_color(colors.text_muted)
                                        .text_size(11.5)
                                        .truncate()
                                        .w_fill();
                                }
                            });
                            let (choose, clear) = two_buttons(
                                ui,
                                colors,
                                t(lang, "settings.background.select"),
                                t(lang, "settings.background.clear"),
                            );
                            if choose {
                                pick_bg = true;
                            }
                            if clear {
                                settings.custom_background_path.clear();
                                settings.custom_background_enabled = false;
                            }
                            slider_row(
                                ui,
                                colors,
                                t(lang, "settings.background.blur"),
                                &mut settings.custom_background_blur,
                                0..=40,
                                "px",
                            );
                            ui.text(t(lang, "settings.background.stretch"))
                                .text_color(colors.text)
                                .text_size(12.5);
                            slider_row(
                                ui,
                                colors,
                                t(lang, "settings.background.scaleX"),
                                &mut settings.custom_background_scale_x,
                                50..=200,
                                "%",
                            );
                            slider_row(
                                ui,
                                colors,
                                t(lang, "settings.background.scaleY"),
                                &mut settings.custom_background_scale_y,
                                50..=200,
                                "%",
                            );
                            if ui
                                .button(t(lang, "settings.background.reset"))
                                .small()
                                .clicked()
                            {
                                settings.custom_background_scale_x = 100;
                                settings.custom_background_scale_y = 100;
                            }
                        });
                    }
                    SettingsTab::Layout => {
                        section_card(ui, colors, t(lang, "settings.tabs.layout"), |ui| {
                            slider_row(
                                ui,
                                colors,
                                t(lang, "settings.sidebarWidth"),
                                &mut settings.sidebar_width,
                                160..=320,
                                "px",
                            );
                            let old_w = settings.card_width;
                            let old_h = settings.card_height;
                            slider_row(
                                ui,
                                colors,
                                t(lang, "settings.cardWidth"),
                                &mut settings.card_width,
                                50..=480,
                                "px",
                            );
                            slider_row(
                                ui,
                                colors,
                                t(lang, "settings.cardHeight"),
                                &mut settings.card_height,
                                40..=360,
                                "px",
                            );
                            if settings.card_width != old_w || settings.card_height != old_h {
                                settings.clamp_icon_to_card();
                            }
                            slider_row(
                                ui,
                                colors,
                                t(lang, "settings.cardFontSize"),
                                &mut settings.card_font_size,
                                9..=18,
                                "px",
                            );
                            let icon_max = icon_scale_max(
                                settings.card_width,
                                settings.card_height,
                            )
                            .max(16);
                            settings.card_icon_scale = settings.card_icon_scale.clamp(16, icon_max);
                            slider_row(
                                ui,
                                colors,
                                t(lang, "settings.cardIconSize"),
                                &mut settings.card_icon_scale,
                                16..=icon_max,
                                "px",
                            );
                        });
                    }
                    SettingsTab::Behavior => {
                        section_card(ui, colors, t(lang, "settings.tabs.behavior"), |ui| {
                            ui.switch(
                                &mut settings.dbl_click_blank_to_hide,
                                t(lang, "settings.behavior.dblClickBlankToHide"),
                            );
                            ui.switch(
                                &mut settings.always_on_top,
                                t(lang, "settings.behavior.alwaysOnTop"),
                            );
                            ui.switch(
                                &mut settings.hide_on_startup,
                                t(lang, "settings.behavior.hideOnStartup"),
                            );
                            ui.switch(
                                &mut settings.use_relative_path,
                                t(lang, "settings.behavior.useRelativePath"),
                            );
                            ui.switch(
                                &mut settings.enable_group_drag_sort,
                                t(lang, "settings.behavior.enableGroupDragSort"),
                            );
                            ui.switch(
                                &mut settings.auto_start,
                                t(lang, "settings.behavior.autoStart"),
                            );
                        });
                    }
                    SettingsTab::Hotkey => {
                        section_card(ui, colors, t(lang, "settings.toggleHotkey"), |ui| {
                            ui.row().w_fill().gap(8).items_center().children(|ui| {
                                ui.text_input(hotkey_draft)
                                    .w_fill()
                                    .placeholder(t(
                                        lang,
                                        "settings.toggleHotkeyPlaceholder",
                                    ));
                                if ui
                                    .button(t(lang, "settings.applyHotkey"))
                                    .primary()
                                    .clicked()
                                {
                                    apply_hotkey = true;
                                }
                            });
                            ui.text(t(lang, "settings.toggleHotkeyHint"))
                                .text_color(colors.text_muted)
                                .text_size(12.0);
                            let current = if applied_hotkey.trim().is_empty() {
                                if lang.is_zh() { "未设置" } else { "Not set" }
                            } else {
                                applied_hotkey.as_str()
                            };
                            ui.text(format!(
                                "{}: {current}",
                                if lang.is_zh() { "当前快捷键" } else { "Current hotkey" }
                            ))
                            .text_color(colors.text_muted)
                            .text_size(12.0);
                        });
                    }
                });
        });
    });

    if ui.key_pressed(Key::Escape) {
        close = true;
    }
    let dismissed = close || ui.dialog_dismissed(DIALOG_SETTINGS);
    if close {
        ui.close_dialog(DIALOG_SETTINGS);
    }
    app.settings_drag = drag;
    if dismissed {
        app.settings_drag = None;
        app.settings_panel_pos = None;
    } else {
        app.settings_panel_pos = Some((panel_x, panel_y));
    }
    app.apply_changed_settings(ui, &old);
    if dismissed {
        return false;
    }
    if pick_bg {
        ui.show_file_dialog(
            "pick-bg",
            FileDialog::open_file()
                .title(t(lang, "dialog.selectBackgroundTitle"))
                .filter(
                    t(lang, "dialog.images"),
                    &["png", "jpg", "jpeg", "webp", "bmp", "gif", "svg"],
                ),
        );
    }
    if apply_hotkey {
        let value = app.hotkey_draft.clone();
        app.parse_or_apply_hotkey(&value);
    }
    true
}
