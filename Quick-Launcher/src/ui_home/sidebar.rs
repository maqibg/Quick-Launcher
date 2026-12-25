use super::*;

pub(super) fn sidebar(ui: &mut Ui<'_>, ctx: &mut HomeCtx<'_>) {
    let colors = ctx.colors;
    let lang = ctx.lang;
    let font_size = ctx.state.settings.font_size as f32;
    let sidebar_width = ctx.state.settings.sidebar_width as f32;
    let group_sort_enabled = ctx.state.settings.enable_group_drag_sort;
    let active_id = ctx.state.active_group_id.clone();
    let custom_bg = ctx.custom_bg_active;

    ui.container(
        Style::column()
            .w(sidebar_width)
            .h_fill()
            .p(10)
            .gap(10)
            .bg(colors.sidebar_bg)
            .border(1, colors.divider),
    )
    .children(|ui| {
        let groups = std::mem::take(&mut ctx.state.groups);
        let (_, blank_resp) = ui
            .scroll()
            .w_fill()
            .fill()
            .gap(6)
            .children_with_response(|ui| {
                for (group_index, group) in groups.iter().enumerate() {
                    let is_active = active_id == group.id;
                    let drop_group_hint = ctx
                        .drop_group
                        .as_ref()
                        .is_some_and(|(id, _)| id == &group.id);
                    let base = Style::row()
                        .w_fill()
                        .h(34)
                        .px(10)
                        .gap(10)
                        .items_center()
                        .rounded(10)
                        .border(
                            1,
                            if drop_group_hint {
                                ACCENT
                            } else if is_active {
                                colors.group_active_border
                            } else {
                                rgba(0, 0, 0, 0.0)
                            },
                        )
                        .bg(if is_active {
                            colors.group_active
                        } else {
                            colors.group_surface
                        });
                    let (_, row) = ui
                        .container(base)
                        .hover(move |s| s.bg(colors.group_hover))
                        .children_with_response(|ui| {
                        let dot = if is_active {
                            rgba(86, 135, 255, 0.90)
                        } else if colors.is_dark {
                            rgba(233, 237, 243, 0.60)
                        } else {
                            rgba(11, 18, 32, 0.45)
                        };
                        ui.canvas(8.0, 8.0).paint(|p| {
                            p.rounded(Rect::new(0.0, 0.0, 8.0, 8.0), 4.0, dot);
                        });
                        let mut name_label = ui
                            .text(&group.name)
                            .text_color(colors.text)
                            .text_size(font_size)
                            .truncate()
                            .w_fill();
                        if custom_bg {
                            name_label = name_label.font_extrabold();
                        }
                        drop(name_label);
                        });
                    if row.hovered() {
                        ui.set_cursor(CursorIcon::Pointer);
                    }
                    if row.clicked() {
                        ctx.actions.push(Action::SelectGroup(group.id.clone()));
                    }
                    if ui.files_hovering() && row.hovered() {
                        *ctx.external_group = Some(group.id.clone());
                    }
                    if group_sort_enabled {
                        let payload = DragGroup {
                            group_id: group.id.clone(),
                        };
                        let _ = ui.drag_source(&row, || payload.clone());
                        let mut target = ui.drop_target::<DragGroup>(&row);
                        let hovered = target.hovered();
                        let relative = target.pointer_relative();
                        let dropped = target.drop();
                        drop(target);
                        if hovered {
                            let after = relative.map(|(_, ry)| ry > 0.5).unwrap_or(false);
                            *ctx.drop_group = Some((group.id.clone(), after));
                        }
                        if let Some(dragged) = dropped {
                            if dragged.group_id != group.id {
                                let after =
                                    relative.map(|(_, ry)| ry > 0.5).unwrap_or(false);
                                ctx.actions.push(Action::ReorderGroup {
                                    group_id: dragged.group_id,
                                    raw_index: group_index + usize::from(after),
                                });
                            }
                        }
                    }
                    {
                        let mut target = ui.drop_target::<DragApp>(&row);
                        let hovered = target.hovered();
                        let dropped = target.drop();
                        drop(target);
                        if hovered {
                            *ctx.drop_group = Some((group.id.clone(), false));
                        }
                        if let Some(dragged) = dropped {
                            if dragged.from_group != group.id {
                                ctx.actions.push(Action::ReorderApp {
                                    app_id: dragged.app_id,
                                    from_group: dragged.from_group,
                                    to_group: group.id.clone(),
                                    raw_index: 0,
                                });
                            }
                        }
                    }
                    let lang = ctx.lang;
                    let actions = &mut *ctx.actions;
                    ui.context_menu(&row).children(|ui| {
                        if ui.menu_item(t(lang, "menu.rename")).clicked() {
                            actions.push(Action::RenameGroup(group.id.clone()));
                        }
                        if ui
                            .menu_item(t(lang, "menu.removeGroup"))
                            .danger()
                            .clicked()
                        {
                            actions.push(Action::RemoveGroup(group.id.clone()));
                        }
                    });
                }

                if !ctx.invalid_ids.is_empty() {
                    let is_active = active_id == INVALID_GROUP_ID;
                    let count = ctx.invalid_ids.len();
                    let label = if ctx.lang.is_zh() {
                        format!("无效 ({count})")
                    } else {
                        format!("Invalid ({count})")
                    };
                    let base = Style::row()
                        .w_fill()
                        .h(34)
                        .px(10)
                        .gap(10)
                        .items_center()
                        .rounded(10)
                        .border(
                            1,
                            if is_active {
                                colors.danger.alpha(0.45)
                            } else {
                                rgba(0, 0, 0, 0.0)
                            },
                        )
                        .bg(if is_active {
                            colors.group_active
                        } else {
                            colors.group_surface
                        });
                    let (_, row) = ui
                        .container(base)
                        .hover(move |s| s.bg(colors.group_hover))
                        .children_with_response(|ui| {
                        ui.canvas(8.0, 8.0).paint(|p| {
                            p.rounded(Rect::new(0.0, 0.0, 8.0, 8.0), 4.0, colors.danger);
                        });
                        let mut label_text = ui
                            .text(label)
                            .text_color(colors.danger)
                            .text_size(font_size)
                            .truncate()
                            .w_fill();
                        if custom_bg {
                            label_text = label_text.font_extrabold();
                        }
                        drop(label_text);
                        });
                    if row.clicked() {
                        ctx.actions.push(Action::SelectGroup(INVALID_GROUP_ID.into()));
                    }
                }

                let dragging_group = ui
                    .drag_payload::<DragGroup>()
                    .is_some();
                if dragging_group {
                    let end_hint = ctx
                        .drop_group
                        .as_ref()
                        .is_some_and(|(id, _)| id == "__end__");
                    let end_style = Style::row()
                        .w_fill()
                        .h(24)
                        .rounded(8)
                        .border(1, if end_hint { ACCENT } else { rgba(0, 0, 0, 0.0) })
                        .bg(if end_hint { colors.accent_soft } else { rgba(0, 0, 0, 0.0) });
                    let (_, end_resp) = ui
                        .container(end_style)
                        .children_with_response(|_| {});
                    let mut target = ui.drop_target::<DragGroup>(&end_resp);
                    let hovered = target.hovered();
                    let dropped = target.drop();
                    drop(target);
                    if hovered {
                        *ctx.drop_group = Some(("__end__".into(), false));
                    }
                    if let Some(dragged) = dropped {
                        ctx.actions.push(Action::ReorderGroup {
                            group_id: dragged.group_id,
                            raw_index: groups.len(),
                        });
                    }
                }
            });
        ctx.state.groups = groups;

        let actions = &mut *ctx.actions;
        ui.context_menu(&blank_resp).children(|ui| {
            if ui.menu_item(t(lang, "menu.addGroup")).clicked() {
                actions.push(Action::AddGroup);
            }
        });

        // Footer buttons are 34 px high, 10 px rounded, translucent dark inputs with a
        // hairline border; the stock outline button uses an opaque panel surface and a
        // much stronger border, so draw them directly.
        ui.grid(60.0).w_fill().gap(8).children(|ui| {
            let actions = &mut *ctx.actions;
            for (index, text) in [
                (0u8, t(lang, "sidebar.settings")),
                (1u8, t(lang, "sidebar.validate")),
            ] {
                let base = Style::row()
                    .w_fill()
                    .h(34)
                    .items_center()
                    .justify_center()
                    .rounded(10)
                    .border(1, colors.border)
                    .bg(colors.input);
                let (_, response) = ui
                    .container(base)
                    .hover(move |s| s.bg(colors.hover))
                    .children_with_response(|ui| {
                        let mut label = ui
                            .text(text)
                            .text_color(colors.text)
                            .text_size(font_size);
                        if custom_bg {
                            label = label.font_extrabold();
                        }
                        drop(label);
                    });
                if response.hovered() {
                    ui.set_cursor(CursorIcon::Pointer);
                }
                if response.clicked() {
                    actions.push(if index == 0 {
                        Action::OpenSettings
                    } else {
                        Action::Validate
                    });
                }
            }
        });
    });
}
