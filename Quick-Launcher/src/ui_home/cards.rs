use super::*;
use cpui::Align;

pub(super) fn main_panel(ui: &mut Ui<'_>, ctx: &mut HomeCtx<'_>) {
    let colors = ctx.colors;
    let lang = ctx.lang;
    let is_searching = !ctx.search.trim().is_empty();
    let card_w = ctx.state.settings.card_width as f32;
    let card_h = ctx.state.settings.card_height as f32;
    let card_font = ctx.state.settings.card_font_size as f32;
    let card_icon = ctx.state.settings.card_icon_scale as f32;
    let group_sort_enabled = ctx.state.settings.enable_group_drag_sort;
    let active_group_id = ctx.state.active_group_id.clone();

    ui.container(Style::column().w_fill().h_fill().p(12).pt(13).gap(12))
        .children(|ui| {
            let items = std::mem::take(&mut ctx.view.items);
            let (_, blank_resp) = ui
                .container(Style::column().w_fill().fill())
                .children_with_response(|ui| {
                    ui.scroll()
                        .w_fill()
                        .fill()
                        .p(2)
                        .children(|ui| {
                    if items.is_empty() {
                        let (title, hint) = if is_searching {
                            (t(lang, "empty.noResults"), t(lang, "empty.noResultsHint"))
                        } else {
                            (t(lang, "empty.title"), t(lang, "empty.hint"))
                        };
                        ui.container(Style::column().w_fill().pt(2)).children(|ui| {
                            ui.container(
                                Style::column()
                                    .w_fill()
                                    .p(18)
                                    .gap(6)
                                    .rounded(14)
                                    .border(1, colors.border)
                                    .bg(colors.empty),
                            )
                            .children(|ui| {
                                ui.text(title)
                                    .text_color(colors.text)
                                    .font_semibold()
                                    .text_size(14.0);
                                ui.text(hint)
                                    .text_color(colors.text_muted)
                                    .text_size(12.0);
                            });
                        });
                        return;
                    }

                    let dragging_app = ui
                        .drag_payload::<DragApp>()
                        .map(|drag| drag.app_id.clone());
                    ui.grid(card_w).w_fill().gap(10).children(|ui| {
                        for item in &items {
                            let app = &item.app;
                            let app_id = app.id.clone();
                            let is_invalid = ctx.invalid_ids.contains(&app_id);
                            let is_selected = ctx.selected.contains(&app_id);
                            let is_dragging =
                                dragging_app.as_deref() == Some(app_id.as_str());
                            let drop_hint = ctx
                                .drop_card_hint
                                .as_ref()
                                .is_some_and(|(id, _)| id == &app_id);
                            let selected_border = if is_selected {
                                ACCENT
                            } else if drop_hint {
                                ACCENT.alpha(0.7)
                            } else {
                                colors.border_soft
                            };
                            let selected_bg = if is_selected {
                                colors.accent_soft
                            } else {
                                colors.card
                            };
                            let border_width = if is_selected { 1.5 } else { 1.0 };
                            let hover = move |s: Style| {
                                s.bg(colors.hover_soft).border(
                                    1.0,
                                    if drop_hint {
                                        ACCENT.alpha(0.7)
                                    } else {
                                        ACCENT.alpha(0.34)
                                    },
                                )
                            };
                            let active = move |s: Style| s.bg(colors.hover_soft);
                            let base = Style::column()
                                .w_fill()
                                // The old cards were 96 px of content plus a 1 px border on each
                                // side, so their outer height was 98 px and rows pitched at 108 px.
                                .h(card_h + 2.0)
                                .px(10.0)
                                .gap(10)
                                .items_center()
                                .justify_center()
                                .rounded(14)
                                .border(border_width, selected_border)
                                .bg(selected_bg)
                                // The original leaves only a faint trace of the source card.
                                .opacity(if is_dragging { 0.22 } else { 1.0 });
                            ui.key(app_id.clone(), |ui| {
                                let (_, card) = ui
                                    .container(base)
                                    .hover(hover)
                                    .active(active)
                                    .children_with_response(|ui| {
                                    icon_tile(
                                        ui,
                                        app,
                                        is_invalid,
                                        card_icon,
                                        colors,
                                        ctx.icons,
                                        ctx.icon_jobs,
                                        ctx.frame,
                                        ctx.dpr,
                                    );
                                    let mut name = ui
                                        .text(&app.name)
                                        .text_color(colors.text.alpha(0.95))
                                        .text_size(card_font)
                                        .text_align(Align::Center)
                                        .truncate()
                                        .w_fill();
                                    if ctx.custom_bg_active {
                                        name = name.font_extrabold();
                                    }
                                    drop(name);
                                    });
                                if card.pressed() {
                                    if ctx
                                        .card_press
                                        .as_ref()
                                        .is_none_or(|press| press.app_id != app_id)
                                    {
                                        if let Some((px, py)) = ui.pointer() {
                                            let rect = card.rect();
                                            *ctx.card_press = Some(crate::app::CardPress {
                                                app_id: app_id.clone(),
                                                grab: ((px - rect.x).max(0.0), (py - rect.y).max(0.0)),
                                            });
                                        }
                                    }
                                } else if ctx
                                    .card_press
                                    .as_ref()
                                    .is_some_and(|press| press.app_id == app_id)
                                {
                                    *ctx.card_press = None;
                                }
                                if card.hovered() {
                                    ui.set_cursor(CursorIcon::Pointer);
                                }
                                if !is_searching && ui.files_hovering() && card.hovered() {
                                    *ctx.external_card = Some((app_id.clone(), true));
                                }

                                if !is_searching {
                                    let grab = ctx
                                        .card_press
                                        .as_ref()
                                        .filter(|press| press.app_id == app_id)
                                        .map_or((card.rect().w * 0.5, card.rect().h * 0.5), |press| {
                                            press.grab
                                        });
                                    let payload = DragApp {
                                        app_id: app_id.clone(),
                                        from_group: item.group_id.clone(),
                                        grab,
                                    };
                                    let _ = ui.drag_source(&card, || payload.clone());
                                    let mut target = ui.drop_target::<DragApp>(&card);
                                    let hovered = target.hovered();
                                    let relative = target.pointer_relative();
                                    let dropped = target.drop();
                                    drop(target);
                                    let before = relative
                                        .map(|(rx, _)| rx < 0.5)
                                        .unwrap_or(true);
                                    if hovered {
                                        *ctx.drop_card = Some((app_id.clone(), before));
                                    }
                                    if let Some(dragged) = dropped {
                                        if dragged.app_id != app_id {
                                            if let Some(target_idx) = ctx
                                                .state
                                                .app_location_in_group(
                                                    &item.group_id,
                                                    &app_id,
                                                )
                                            {
                                                ctx.actions.push(Action::ReorderApp {
                                                    app_id: dragged.app_id,
                                                    from_group: dragged.from_group,
                                                    to_group: item.group_id.clone(),
                                                    raw_index: target_idx
                                                        + usize::from(!before),
                                                });
                                            }
                                        }
                                    }
                                }

                                if card.clicked() {
                                    let cmd = ui.input().command;
                                    let shift = ui.input().shift;
                                    ctx.actions.push(Action::AppClick {
                                        app_id: app_id.clone(),
                                        toggle: cmd && !shift,
                                        range: shift,
                                    });
                                }

                                let actions = &mut *ctx.actions;
                                let groups = &ctx.state.groups;
                                let item_group = item.group_id.clone();
                                let item_app_id = app_id.clone();
                                let lang = ctx.lang;
                                ui.context_menu(&card).children(|ui| {
                                    if ui.menu_item(t(lang, "menu.open")).clicked() {
                                        actions.push(Action::Launch {
                                            app_id: item_app_id.clone(),
                                            admin: None,
                                        });
                                    }
                                    if ui
                                        .menu_item(t(lang, "menu.runAsAdmin"))
                                        .clicked()
                                    {
                                        actions.push(Action::Launch {
                                            app_id: item_app_id.clone(),
                                            admin: Some(true),
                                        });
                                    }
                                    if ui.menu_item(t(lang, "menu.openWith")).clicked() {
                                        actions.push(Action::OpenWith(item_app_id.clone()));
                                    }
                                    if ui
                                        .menu_item(t(lang, "menu.openFolder"))
                                        .clicked()
                                    {
                                        actions.push(Action::OpenFolder(item_app_id.clone()));
                                    }
                                    if ui.menu_item(t(lang, "menu.edit")).clicked() {
                                        actions.push(Action::OpenEditor(item_app_id.clone()));
                                    }
                                    let has_targets =
                                        groups.iter().any(|g| g.id != item_group);
                                    if has_targets {
                                        ui.menu_separator();
                                        ui.submenu(t(lang, "menu.copyTo")).children(|ui| {
                                            for group in
                                                groups.iter().filter(|g| g.id != item_group)
                                            {
                                                if ui.menu_item(&group.name).clicked() {
                                                    actions.push(Action::CopyAppTo {
                                                        app_id: item_app_id.clone(),
                                                        target_group: group.id.clone(),
                                                    });
                                                }
                                            }
                                        });
                                        ui.submenu(t(lang, "menu.moveTo")).children(|ui| {
                                            for group in
                                                groups.iter().filter(|g| g.id != item_group)
                                            {
                                                if ui.menu_item(&group.name).clicked() {
                                                    actions.push(Action::MoveAppTo {
                                                        app_id: item_app_id.clone(),
                                                        target_group: group.id.clone(),
                                                    });
                                                }
                                            }
                                        });
                                    }
                                    ui.menu_separator();
                                    if ui
                                        .menu_item(t(lang, "menu.remove"))
                                        .danger()
                                        .clicked()
                                    {
                                        actions.push(Action::RemoveApp(item_app_id.clone()));
                                    }
                                });
                            });
                        }
                    });

                        });
                });

            // Blank scroll area: right-click menu, double-click to hide, card drop at end.
            if ui.is_dragging() {
                let mut target = ui.drop_target::<DragApp>(&blank_resp);
                let hovered = target.hovered();
                let dropped = target.drop();
                drop(target);
                if hovered && ctx.drop_card.is_none() {
                    *ctx.drop_end = true;
                }
                if let Some(dragged) = dropped {
                    if active_group_id != INVALID_GROUP_ID {
                        ctx.actions.push(Action::ReorderApp {
                            app_id: dragged.app_id,
                            from_group: dragged.from_group,
                            to_group: active_group_id.clone(),
                            raw_index: usize::MAX,
                        });
                    }
                }
            }

            if !ctx.modal_open
                && blank_resp.double_clicked()
                && ctx.state.settings.dbl_click_blank_to_hide
            {
                ctx.actions.push(Action::HideWindow);
            }

            let dropped_files = ui.dropped_files().to_vec();
            if !dropped_files.is_empty() {
                let target_group = if let Some(hovered_group) = ctx.external_group.clone() {
                    Some((hovered_group, Some(0usize)))
                } else if active_group_id != INVALID_GROUP_ID {
                    let index = if !is_searching {
                        ctx.external_card.as_ref().and_then(|(id, before)| {
                            ctx.state
                                .app_location_in_group(&active_group_id, id)
                                .map(|idx| idx + usize::from(!*before))
                        })
                    } else {
                        None
                    };
                    Some((active_group_id.clone(), index))
                } else {
                    None
                };
                if let Some((group_id, index)) = target_group {
                    ctx.actions.push(Action::DropFiles {
                        paths: dropped_files,
                        group_id,
                        index,
                    });
                }
            }

            let actions = &mut *ctx.actions;
            let lang = ctx.lang;
            ui.context_menu(&blank_resp).children(|ui| {
                if ui.menu_item(t(lang, "menu.addApp")).clicked() {
                    actions.push(Action::PickApps);
                }
                if ui.menu_item(t(lang, "menu.addUwpApp")).clicked() {
                    actions.push(Action::OpenUwp);
                }
                if ui.menu_item(t(lang, "menu.addUrl")).clicked() {
                    actions.push(Action::OpenNewUrl);
                }
                if ui.menu_item(t(lang, "menu.addScript")).clicked() {
                    actions.push(Action::OpenNewScript);
                }
                if ui.menu_item(t(lang, "menu.addBuiltin")).clicked() {
                    actions.push(Action::OpenBuiltin);
                }
            });

            ctx.view.items = items;
            context_menu_hint(ui, ctx, group_sort_enabled, lang);

            if !ctx.selected.is_empty() {
                selection_bar(ui, ctx);
            }
        });
}

/// The original drag image is a smaller, see-through copy of the whole card anchored at the
/// point where it was grabbed, with a deep shadow lifting it off the wallpaper. It is drawn
/// above everything else but never takes the pointer, so drop targets underneath stay live.
pub(super) fn drag_ghost(ui: &mut Ui<'_>, ctx: &mut HomeCtx<'_>) {
    let Some(drag) = ui.drag_payload::<DragApp>().cloned() else {
        return;
    };
    let Some((px, py)) = ui.pointer() else {
        return;
    };
    let Some(app) = ctx
        .state
        .groups
        .iter()
        .flat_map(|group| group.apps.iter())
        .find(|app| app.id == drag.app_id)
        .cloned()
    else {
        return;
    };
    let colors = ctx.colors;
    let settings = &ctx.state.settings;
    let tile = settings.card_icon_scale as f32;
    let card_font = settings.card_font_size as f32;
    let invalid = ctx.invalid_ids.contains(&app.id);
    let custom_bg = ctx.custom_bg_active;
    let ghost = Style::column()
        .absolute()
        .left(px - drag.grab.0)
        .top(py - drag.grab.1)
        .h((settings.card_height as f32 + 2.0) * 0.98)
        .gap(10)
        .items_center()
        .justify_center()
        .rounded(14)
        .border(1, colors.border_soft)
        .bg(colors.card)
        .opacity(0.6)
        .shadow(40.0, 14.0, rgba(0, 0, 0, 0.35));
    ui.container(ghost).children(|ui| {
        icon_tile(
            ui,
            &app,
            invalid,
            tile,
            colors,
            ctx.icons,
            ctx.icon_jobs,
            ctx.frame,
            ctx.dpr,
        );
        ui.container(Style::row().px(10)).children(|ui| {
            let mut label = ui
                .text(&app.name)
                .text_color(colors.text.alpha(0.95))
                .text_size(card_font);
            if custom_bg {
                label = label.font_extrabold();
            }
            drop(label);
        });
    });
}
