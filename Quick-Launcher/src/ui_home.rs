use crate::app::Action;
use crate::builtins::find_builtin;
use crate::i18n::{t, Lang};
use crate::icons::{IconCache, IconJob};
use crate::icon::pick_icon_size;
use crate::model::{
    entry_kind, AppEntry, EntryKind, LauncherState, INVALID_GROUP_ID,
};
use crate::theme::{rgba, Colors, ACCENT};
use cpui::{
    Bitmap, Color, CursorIcon, Gradient, IconName, Key, Place, Rect, Shortcut, Style, Ui,
};
use std::collections::HashSet;
use std::sync::mpsc::Sender;

mod cards;
mod sidebar;
mod topbar;

use cards::main_panel;
use sidebar::sidebar;
use topbar::topbar;

#[derive(Clone, Debug)]
pub struct ViewItem {
    pub app: AppEntry,
    pub group_id: String,
}

#[derive(Default)]
pub struct ViewCache {
    initialized: bool,
    query: String,
    revision: u64,
    active_group: String,
    invalid_count: usize,
    pub items: Vec<ViewItem>,
}

impl ViewCache {
    pub fn ensure(
        &mut self,
        state: &LauncherState,
        query: &str,
        revision: u64,
        invalid_ids: &HashSet<String>,
    ) {
        let invalid_count = invalid_ids.len();
        let active_group = state.active_group_id.clone();
        if self.initialized
            && self.revision == revision
            && self.query == query
            && self.active_group == active_group
            && self.invalid_count == invalid_count
        {
            return;
        }
        self.initialized = true;
        self.revision = revision;
        self.query.clear();
        self.query.push_str(query);
        self.active_group = active_group;
        self.invalid_count = invalid_count;
        self.items.clear();

        let needle = query.trim().to_lowercase();
        if !needle.is_empty() {
            for group in &state.groups {
                for app in &group.apps {
                    let searchable = app.searchable_lower();
                    if searchable.contains(&needle) {
                        self.items.push(ViewItem {
                            app: app.clone(),
                            group_id: group.id.clone(),
                        });
                    }
                }
            }
        } else if state.active_group_id == INVALID_GROUP_ID {
            for group in &state.groups {
                for app in &group.apps {
                    if invalid_ids.contains(&app.id) {
                        self.items.push(ViewItem {
                            app: app.clone(),
                            group_id: group.id.clone(),
                        });
                    }
                }
            }
        } else if let Some(group) = state
            .groups
            .iter()
            .find(|g| g.id == state.active_group_id)
        {
            for app in &group.apps {
                self.items.push(ViewItem {
                    app: app.clone(),
                    group_id: group.id.clone(),
                });
            }
        }
    }
}

pub struct HomeCtx<'a> {
    pub state: &'a mut LauncherState,
    pub lang: Lang,
    pub colors: Colors,
    pub search: &'a mut String,
    pub selected: &'a mut HashSet<String>,
    pub last_clicked: &'a mut Option<String>,
    pub invalid_ids: &'a HashSet<String>,
    pub view: &'a mut ViewCache,
    pub state_revision: u64,
    pub icons: &'a mut IconCache,
    pub icon_jobs: Option<&'a Sender<IconJob>>,
    pub frame: u64,
    pub actions: &'a mut Vec<Action>,
    pub modal_open: bool,
    pub dpr: f32,
    pub custom_bg_active: bool,
    pub backdrop: &'a Bitmap,
    pub drop_card: &'a mut Option<(String, bool)>,
    /// Last frame's drop target, so its highlight is painted while the drag is still held.
    pub drop_card_hint: Option<(String, bool)>,
    pub drop_group: &'a mut Option<(String, bool)>,
    pub drop_end: &'a mut bool,
    pub external_group: &'a mut Option<String>,
    pub external_card: &'a mut Option<(String, bool)>,
    pub card_press: &'a mut Option<crate::app::CardPress>,
    pub was_searching: &'a mut bool,
}

#[derive(Clone)]
struct DragApp {
    app_id: String,
    from_group: String,
    grab: (f32, f32),
}

#[derive(Clone)]
struct DragGroup {
    group_id: String,
}

pub fn ui_home(ui: &mut Ui<'_>, ctx: &mut HomeCtx<'_>) {
    ctx.drop_card_hint = if ui.is_dragging() {
        ctx.drop_card.clone()
    } else {
        None
    };
    *ctx.drop_card = None;
    *ctx.drop_group = None;
    *ctx.drop_end = false;
    *ctx.external_group = None;
    *ctx.external_card = None;

    let (win_w, win_h) = ui.window_size();
    if win_w <= 0.0 || win_h <= 0.0 {
        return;
    }
    ui.stack().fill().children(|ui| {
        ui.image(ctx.backdrop).size(win_w, win_h).alt("");
        ui.column().fill().children(|ui| {
            topbar(ui, ctx, win_w);
            // Search results always reflect the query the user just typed.
            ctx.view.ensure(
                ctx.state,
                ctx.search,
                ctx.state_revision,
                ctx.invalid_ids,
            );
            ui.row().fill().children(|ui| {
                sidebar(ui, ctx);
                main_panel(ui, ctx);
            });
        });
        cards::drag_ghost(ui, ctx);
    });
}

fn context_menu_hint(
    _ui: &mut Ui<'_>,
    _ctx: &mut HomeCtx<'_>,
    _group_sort_enabled: bool,
    _lang: Lang,
) {
    // Reserved hook for overlay hints; card and group targets render their own highlight.
}

fn selection_bar(ui: &mut Ui<'_>, ctx: &mut HomeCtx<'_>) {
    let colors = ctx.colors;
    let lang = ctx.lang;
    let count = ctx.selected.len();
    let active_id = ctx.state.active_group_id.clone();
    let actions = &mut *ctx.actions;
    let groups = &ctx.state.groups;
    ui.container(
        Style::row()
            .w_fill()
            .p(8)
            .gap(8)
            .items_center()
            .rounded(12)
            .border(1, colors.border)
            .bg(colors.surface_strong),
    )
    .children(|ui| {
        ui.text(if lang.is_zh() {
            format!("已选 {count} 项")
        } else {
            format!("{count} selected")
        })
        .text_color(colors.text)
        .font_semibold()
        .text_size(12.0);
        if ui
            .button(t(lang, "selection.delete"))
            .danger()
            .small()
            .clicked()
        {
            actions.push(Action::RemoveSelected);
        }
        ui.container(Style::row().w(1).h(20).bg(colors.border)).children(|_| {});
        ui.text(t(lang, "menu.moveTo"))
            .text_color(colors.text_muted)
            .text_size(12.0);
        ui.flow().gap(6).children(|ui| {
            for group in groups.iter().filter(|g| g.id != active_id) {
                if ui.button(&group.name).small().clicked() {
                    actions.push(Action::MoveSelectedTo(group.id.clone()));
                }
            }
        });
        ui.spacer();
        if ui
            .button("✕")
            .ghost()
            .small()
            .tooltip("Esc")
            .clicked()
        {
            actions.push(Action::ClearSelection);
        }
    });
}

pub(crate) fn icon_tile(
    ui: &mut Ui<'_>,
    app: &AppEntry,
    invalid: bool,
    tile: f32,
    colors: Colors,
    icons: &mut IconCache,
    jobs: Option<&Sender<IconJob>>,
    frame: u64,
    dpr: f32,
) {
    let radius = tile / 3.5;
    if invalid {
        ui.container(
            Style::stack()
                .size(tile, tile)
                .rounded(radius)
                .bg(rgba(58, 58, 58, 0.88))
                .items_center()
                .justify_center(),
        )
        .children(|ui| {
            ui.icon(IconName::Close)
                .size((tile * 0.45).max(14.0))
                .text_color(colors.danger);
        });
        return;
    }
    let kind = entry_kind(&app.path);
    let display_img = (tile * 0.72).max(12.0);
    let bucket = pick_icon_size(display_img, dpr);
    let lookup = match kind {
        EntryKind::Url => None,
        EntryKind::Script => None,
        EntryKind::Builtin => {
            let id = app.path.strip_prefix(crate::model::BUILTIN_PREFIX).unwrap_or("");
            Some(format!("builtin:{id}"))
        }
        EntryKind::Uwp => Some(format!(
            "shell:AppsFolder\\{}",
            app.path.strip_prefix(crate::model::UWP_PREFIX).unwrap_or("")
        )),
        EntryKind::Desktop => {
            let resolved = crate::platform::resolve_launch_path(&app.path);
            Some(resolved)
        }
    };
    let bitmap = lookup
        .as_deref()
        .and_then(|path| icons.request(path, bucket, frame, jobs));
    if let Some(bitmap) = bitmap {
        ui.container(
            Style::stack()
                .size(tile, tile)
                .rounded(radius)
                .bg(if colors.is_dark {
                    rgba(255, 255, 255, 0.08)
                } else {
                    rgba(255, 255, 255, 0.55)
                })
                .items_center()
                .justify_center(),
        )
        .children(|ui| {
            ui.image(&bitmap).size(display_img, display_img).alt("");
        });
        return;
    }
    let (from, to, glyph) = match kind {
        EntryKind::Url => (
            Color::hex(0x38bdf8),
            Color::hex(0x2563eb),
            "U".to_string(),
        ),
        EntryKind::Script => (
            Color::hex(0x6366f1),
            Color::hex(0x1d4ed8),
            "S".to_string(),
        ),
        EntryKind::Builtin => {
            let id = app.path.strip_prefix(crate::model::BUILTIN_PREFIX).unwrap_or("");
            if let Some(item) = find_builtin(id) {
                (
                    Color::hex(item.color_start),
                    Color::hex(item.color_end),
                    item.icon_text.to_string(),
                )
            } else {
                (ACCENT, Color::hex(0x18c8db), "•".to_string())
            }
        }
        _ => (
            Color::hex(0x5687ff),
            Color::hex(0x18c8db),
            app.name
                .chars()
                .next()
                .and_then(|c| c.to_uppercase().next())
                .unwrap_or('?')
                .to_string(),
        ),
    };
    ui.container(
        Style::stack()
            .size(tile, tile)
            .rounded(radius)
            .bg_gradient(Gradient::linear(135.0, from, to))
            .items_center()
            .justify_center(),
    )
    .children(|ui| {
        let size = if glyph.chars().count() > 1 {
            (tile * 0.30).max(11.0)
        } else {
            (tile * 0.36).max(12.0)
        };
        ui.text(glyph)
            .text_color(Color::hex(0xffffff))
            .font_bold()
            .text_size(size);
    });
}
