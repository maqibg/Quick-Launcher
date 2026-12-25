use super::*;

/// The original top bar drew its window controls as 12 px line icons inside 36 x 32
/// bordered buttons. Draw the same geometry directly so the stroke weights match.
fn window_control_icon(ui: &mut Ui<'_>, kind: u8, color: Color) {
    match kind {
        0 => {
            ui.canvas(12.0, 2.0).paint(|p| {
                p.rounded(Rect::new(0.0, 0.0, 12.0, 2.0), 1.0, color);
            });
        }
        1 => {
            ui.canvas(12.0, 12.0).paint(|p| {
                // <rect x="1" y="1" width="10" height="10" rx="2" stroke-width="1.5"/>
                let stroke = 1.5;
                p.line((3.0, 1.25), (9.0, 1.25), stroke, color);
                p.line((3.0, 10.75), (9.0, 10.75), stroke, color);
                p.line((1.25, 3.0), (1.25, 9.0), stroke, color);
                p.line((10.75, 3.0), (10.75, 9.0), stroke, color);
            });
        }
        _ => {
            ui.canvas(12.0, 12.0).paint(|p| {
                // <path d="M2 2l8 8M10 2l-8 8" stroke-width="1.5" stroke-linecap="round"/>
                p.line((2.0, 2.0), (10.0, 10.0), 1.5, color);
                p.line((10.0, 2.0), (2.0, 10.0), 1.5, color);
            });
        }
    }
}

pub(super) fn topbar(ui: &mut Ui<'_>, ctx: &mut HomeCtx<'_>, win_w: f32) {
    let lang = ctx.lang;
    let colors = ctx.colors;
    let font_size = ctx.state.settings.font_size as f32;
    let custom_bg = ctx.custom_bg_active;
    let title_style = if custom_bg {
        Style::row().px(8).py(3).rounded(8).bg(colors.title_bg)
    } else {
        Style::row()
    };
    ui.container(
        Style::row()
            .w_fill()
            .h(44)
            .pl(12)
            .pr(13)
            .gap(10)
            .items_center()
            .bg(colors.topbar_bg)
            .border(1, colors.divider),
    )
    .children(|ui| {
        let maximized = ui.window_maximized();
        let (_, drag_area) = ui
            .container(Style::row().w_fill().h_fill().items_center())
            .children_with_response(|ui| {
                ui.container(title_style).children(|ui| {
                    let mut title = ui
                        .text(t(lang, "app.title"))
                        .text_size(font_size)
                        .text_color(colors.text.alpha(0.95))
                        .letter_spacing(0.2);
                    if custom_bg {
                        title = title.font_extrabold();
                    }
                    drop(title);
                });
            });
        // The original waits until the press leaves a 4 px dead zone before moving the
        // window, so a click with a shaky hand does not nudge it. `Ui::drag_window` keeps
        // that threshold, unlike `Container::drag_window` which starts on the first move.
        if drag_area.pressed() {
            ui.drag_window();
        }
        if drag_area.double_clicked() {
            ui.set_window_maximized(!maximized);
        }

        ui.container(Style::row().gap(6).items_center()).children(|ui| {
            let button = Style::row()
                .w(36)
                .h(32)
                .items_center()
                .justify_center()
                .rounded(10)
                .border(1, colors.border)
                .bg(colors.input);

            let (_, minimize) = ui
                .container(button)
                .hover(move |s| s.bg(colors.hover))
                .children_with_response(|ui| window_control_icon(ui, 0, colors.text));
            if minimize.hovered() {
                ui.set_cursor(CursorIcon::Pointer);
            }
            if minimize.clicked() {
                ui.minimize_window();
            }

            let (_, maximize) = ui
                .container(button)
                .hover(move |s| s.bg(colors.hover))
                .children_with_response(|ui| {
                    window_control_icon(ui, if maximized { 2 } else { 1 }, colors.text)
                });
            if maximize.hovered() {
                ui.set_cursor(CursorIcon::Pointer);
            }
            if maximize.clicked() {
                ui.set_window_maximized(!maximized);
            }

            let (_, close) = ui
                .container(button)
                .hover(move |s| {
                    s.bg(rgba(255, 90, 90, 0.22))
                        .border(1, rgba(255, 90, 90, 0.40))
                })
                .children_with_response(|ui| window_control_icon(ui, 2, colors.text));
            if close.hovered() {
                ui.set_cursor(CursorIcon::Pointer);
            }
            if close.clicked() {
                ctx.actions.push(Action::HideWindow);
            }
        });
    });

    // The original search box floats centred in the window: a 10 px rounded, 1 px
    // bordered translucent input with no leading icon and no clear button.
    let search_w = if custom_bg {
        (win_w * 0.43142).min(420.0)
    } else {
        (win_w * 0.40).clamp(140.0, 420.0)
    };
    let search_x = ((win_w - search_w) * 0.5).max(8.0);
    let escape_for_search =
        !ctx.modal_open && !ctx.search.trim().is_empty() && ui.take_key(Key::Escape);
    let mut search_changed = false;
    let mut search_focused = false;
    ui.overlay(Place::At(search_x, 5.0))
        .children(|ui| {
            ui.container(
                Style::row()
                    .w(search_w)
                    .h(34)
                    .px(11)
                    .items_center()
                    .rounded(10)
                    .border(1, colors.border)
                    .bg(colors.input),
            )
            .children(|ui| {
                let search = ui
                    .text_input(ctx.search)
                    .unframed()
                    .w_fill()
                    .placeholder(t(lang, "topbar.searchPlaceholder"))
                    .response();
                search_changed = search.changed();
                search_focused = search.focused();
                if !ctx.modal_open && ui.shortcut_pressed(Shortcut::command('f')) {
                    ui.focus(&search);
                }
            });
        });
    if escape_for_search {
        ctx.search.clear();
    }
    let searching = !ctx.search.trim().is_empty();
    if search_changed && searching != *ctx.was_searching {
        ctx.selected.clear();
        *ctx.last_clicked = None;
    }
    *ctx.was_searching = searching;

    if !ctx.modal_open {
        if ui.key_pressed(Key::Escape) {
            if !ctx.selected.is_empty() {
                ctx.selected.clear();
                *ctx.last_clicked = None;
            }
        }
        if !search_focused && ui.shortcut_pressed(Shortcut::command('a')) {
            for item in &ctx.view.items {
                ctx.selected.insert(item.app.id.clone());
            }
        }
        if !ctx.selected.is_empty() && ui.key_pressed(Key::Delete) {
            ctx.actions.push(Action::RemoveSelected);
        }
    }
}
