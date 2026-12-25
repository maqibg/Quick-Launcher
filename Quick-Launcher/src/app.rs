use crate::background::{
    default_bitmap, BgJob, BgKey, BgResult,
};
use crate::i18n::{t, Lang};
use crate::icons::{IconCache, IconJob, IconResult};
use crate::model::{LauncherState, UwpAppInfo, INVALID_GROUP_ID};
use crate::platform;
use crate::storage;
use crate::theme::{appearance_for, build_fonts, build_themes};
use crate::ui_dialogs::{Dialog, SettingsTab};
use crate::ui_home::ViewCache;
use cpui::{Bitmap, Options, Shortcut, Ui, Waker};
use cpui_desktop::{GlobalShortcuts, SingleInstance, Tray};
use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

mod actions;
mod backdrop;
mod desktop;
mod items;
mod runtime;
mod settings;
#[cfg(test)]
mod tests;

pub use desktop::create_instance;

pub const APP_ID: &str = "com.cat.quick-launcher.cpui";
const SAVE_DEBOUNCE: Duration = Duration::from_millis(350);
const BG_DEBOUNCE: Duration = Duration::from_millis(120);

pub(crate) const DIALOG_EDITOR: &str = "app-editor";
pub(crate) const DIALOG_NEW_URL: &str = "new-url";
pub(crate) const DIALOG_NEW_SCRIPT: &str = "new-script";
pub(crate) const DIALOG_BUILTIN: &str = "builtin-picker";
pub(crate) const DIALOG_UWP: &str = "uwp-picker";
pub(crate) const DIALOG_RENAME: &str = "rename-group";
pub(crate) const DIALOG_SETTINGS: &str = "settings";

#[derive(Clone, Copy)]
pub(crate) struct PanelDrag {
    pub pointer: (f32, f32),
    pub origin: (f32, f32),
}

#[derive(Clone)]
pub(crate) struct CardPress {
    pub app_id: String,
    /// Where inside the card the press landed, kept so the drag ghost stays under the pointer.
    pub grab: (f32, f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, Debug)]
pub(crate) struct ToastMessage {
    pub text: String,
    pub kind: ToastKind,
}

#[derive(Clone, Debug)]
pub(crate) enum Action {
    SelectGroup(String),
    AppClick {
        app_id: String,
        toggle: bool,
        range: bool,
    },
    Launch {
        app_id: String,
        admin: Option<bool>,
    },
    OpenEditor(String),
    RemoveApp(String),
    MoveAppTo {
        app_id: String,
        target_group: String,
    },
    CopyAppTo {
        app_id: String,
        target_group: String,
    },
    RemoveSelected,
    MoveSelectedTo(String),
    ClearSelection,
    AddGroup,
    RenameGroup(String),
    RemoveGroup(String),
    OpenNewUrl,
    OpenNewScript,
    OpenBuiltin,
    OpenUwp,
    OpenSettings,
    PickApps,
    Validate,
    ReorderApp {
        app_id: String,
        from_group: String,
        to_group: String,
        raw_index: usize,
    },
    ReorderGroup {
        group_id: String,
        raw_index: usize,
    },
    HideWindow,
    OpenWith(String),
    OpenFolder(String),
    DropFiles {
        paths: Vec<PathBuf>,
        group_id: String,
        index: Option<usize>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ThemeKey {
    theme: String,
    font_size: u32,
    font_color: String,
    language: String,
}

pub struct LauncherApp {
    pub(crate) state: LauncherState,
    pub(crate) lang: Lang,
    instance: SingleInstance,
    started: bool,
    workers_ready: bool,
    worker_waker: Option<Waker>,
    tray: Option<Tray>,
    tray_lang: Option<Lang>,
    shortcuts: Option<GlobalShortcuts>,
    pub(crate) active_hotkey: Option<Shortcut>,
    app_icon: Bitmap,

    pub(crate) search: String,
    pub(crate) selected: HashSet<String>,
    pub(crate) last_clicked: Option<String>,
    pub(crate) invalid_ids: HashSet<String>,
    pub(crate) view: ViewCache,
    pub(crate) state_revision: u64,
    pub(crate) frame: u64,
    was_searching: bool,
    last_real_group_id: String,

    pub(crate) icons: IconCache,
    pub(crate) icon_jobs: Option<Sender<IconJob>>,
    icon_job_rx: Option<Arc<Mutex<Receiver<IconJob>>>>,
    icon_result_tx: Sender<IconResult>,
    icon_results: Receiver<IconResult>,

    bg_jobs: Option<Sender<BgJob>>,
    bg_job_rx: Option<Receiver<BgJob>>,
    bg_result_tx: Sender<BgResult>,
    bg_results: Receiver<BgResult>,
    uwp_result_tx: Sender<Result<Vec<UwpAppInfo>, String>>,
    uwp_results: Receiver<Result<Vec<UwpAppInfo>, String>>,
    pub(crate) uwp_loading: bool,
    pub(crate) uwp_cache: Option<Vec<UwpAppInfo>>,
    pub(crate) bg_ready: Option<(BgKey, Bitmap)>,
    bg_desired: Option<(BgKey, Instant)>,
    bg_last_requested: Option<BgKey>,
    bg_error: Option<(BgKey, String)>,
    bg_toast_key: Option<BgKey>,
    bg_rev: u64,
    default_dark_bg: Bitmap,
    default_light_bg: Bitmap,

    dirty_since: Option<Instant>,
    save_error_shown: bool,

    pub(crate) dialog: Option<Dialog>,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) hotkey_draft: String,
    /// Where the floating settings panel was dragged to, and the press that is moving it.
    pub(crate) settings_panel_pos: Option<(f32, f32)>,
    pub(crate) settings_drag: Option<PanelDrag>,
    pub(crate) toasts: VecDeque<ToastMessage>,

    applied_theme: Option<ThemeKey>,
    applied_title_lang: Option<Lang>,
    applied_always_on_top: Option<bool>,

    pub(crate) drop_card: Option<(String, bool)>,
    pub(crate) drop_group: Option<(String, bool)>,
    pub(crate) drop_end: bool,
    pub(crate) external_group: Option<String>,
    pub(crate) external_card: Option<(String, bool)>,
    pub(crate) card_press: Option<CardPress>,
    startup_warning: Option<String>,
}

impl LauncherApp {
    pub fn new(instance: SingleInstance) -> Self {
        let loaded = storage::load_state();
        let mut startup_warning = None;
        let mut state = match loaded {
            Ok(Some(state)) => state,
            Ok(None) => {
                let mut fresh = LauncherState::default();
                fresh.settings.language = platform::system_language().to_string();
                fresh.normalize();
                if let Err(e) = storage::save_state(&fresh) {
                    startup_warning = Some(format!("save failed: {e}"));
                }
                fresh
            }
            Err(e) => {
                startup_warning = Some(format!("load failed: {e}"));
                let mut fresh = LauncherState::default();
                fresh.settings.language = platform::system_language().to_string();
                fresh.normalize();
                fresh
            }
        };
        if state.settings.language.trim().is_empty() {
            state.settings.language = platform::system_language().to_string();
        }
        state.settings.normalize();
        state.normalize();
        let lang = Lang::from_setting(&state.settings.language);
        let last_real_group_id = if state.active_group_id != INVALID_GROUP_ID
            && state.groups.iter().any(|g| g.id == state.active_group_id)
        {
            state.active_group_id.clone()
        } else {
            state
                .groups
                .first()
                .map(|g| g.id.clone())
                .unwrap_or_default()
        };
        if state.active_group_id != INVALID_GROUP_ID {
            state.active_group_id = last_real_group_id.clone();
        }
        let data_dir = storage::data_dir().unwrap_or_else(|_| {
            platform::app_base_dir()
                .map(|p| p.join("data"))
                .unwrap_or_else(|| std::env::temp_dir().join("quick-launcher"))
        });
        let icons = IconCache::new(&data_dir);
        let (icon_job_tx, icon_job_rx) = mpsc::channel();
        let (icon_result_tx, icon_results) = mpsc::channel();
        let (bg_jobs, bg_job_rx) = mpsc::channel();
        let (bg_result_tx, bg_results) = mpsc::channel();
        let (uwp_result_tx, uwp_results) = mpsc::channel();
        let app_icon = Bitmap::from_png(include_bytes!("../assets/icon.png"))
            .unwrap_or_else(|_| Bitmap::from_rgba(1, 1, [86, 135, 255, 255]).expect("1x1"));
        let hotkey_draft = state.settings.toggle_hotkey.clone();
        let default_dark_bg = default_bitmap(false);
        let default_light_bg = default_bitmap(true);
        let mut app = Self {
            state,
            lang,
            instance,
            started: false,
            workers_ready: false,
            worker_waker: None,
            tray: None,
            tray_lang: None,
            shortcuts: None,
            active_hotkey: None,
            app_icon,
            search: String::new(),
            selected: HashSet::new(),
            last_clicked: None,
            invalid_ids: HashSet::new(),
            view: ViewCache::default(),
            state_revision: 1,
            frame: 0,
            was_searching: false,
            last_real_group_id,
            icons,
            icon_jobs: Some(icon_job_tx),
            icon_job_rx: Some(Arc::new(Mutex::new(icon_job_rx))),
            icon_result_tx,
            icon_results,
            bg_jobs: Some(bg_jobs),
            bg_job_rx: Some(bg_job_rx),
            bg_result_tx,
            bg_results,
            uwp_result_tx,
            uwp_results,
            uwp_loading: false,
            uwp_cache: None,
            bg_ready: None,
            bg_desired: None,
            bg_last_requested: None,
            bg_error: None,
            bg_toast_key: None,
            bg_rev: 0,
            default_dark_bg,
            default_light_bg,
            dirty_since: None,
            save_error_shown: false,
            dialog: None,
            settings_tab: SettingsTab::Appearance,
            hotkey_draft,
            settings_panel_pos: None,
            settings_drag: None,
            toasts: VecDeque::new(),
            applied_theme: None,
            applied_title_lang: None,
            applied_always_on_top: None,
            drop_card: None,
            drop_group: None,
            drop_end: false,
            external_group: None,
            external_card: None,
            card_press: None,
            startup_warning,
        };
        if let Some(warning) = app.startup_warning.take() {
            app.toast_info(format!("Quick-Launcher: {warning}"));
        }
        app
    }

    pub fn shared_options(&self) -> Options {
        let (light, dark, _) = build_themes(&self.state.settings);
        Options::new(t(self.lang, "app.title"))
            .appearance(appearance_for(&self.state.settings))
            .themes(light, dark)
            .fonts(build_fonts(&self.state.settings))
    }

    pub(super) fn window_options(&self) -> Options {
        let settings = &self.state.settings;
        let (light, dark, _) = build_themes(settings);
        Options::new(t(self.lang, "app.title"))
            .size(800, 600)
            .min_size(520, 360)
            .centered()
            .decorations(false)
            .always_on_top(settings.always_on_top)
            .visible(!settings.hide_on_startup)
            .icon(self.app_icon.clone())
            .appearance(appearance_for(settings))
            .themes(light, dark)
            .fonts(build_fonts(settings))
    }


    pub(crate) fn mark_dirty(&mut self) {
        self.dirty_since = Some(Instant::now());
        self.save_error_shown = false;
    }

    pub(crate) fn structure_changed(&mut self) {
        self.state_revision = self.state_revision.wrapping_add(1);
        self.mark_dirty();
    }

    pub(crate) fn save_now(&mut self) {
        self.dirty_since = None;
        if let Err(e) = storage::save_state(&self.state) {
            if !self.save_error_shown {
                self.save_error_shown = true;
                self.toast_error(format!("{}: {e}", t(self.lang, "toast.saveFailed")));
            }
        }
    }

    pub(super) fn tick_save(&mut self, ui: &mut Ui<'_>) {
        let Some(since) = self.dirty_since else {
            return;
        };
        let elapsed = since.elapsed();
        if elapsed >= SAVE_DEBOUNCE {
            self.save_now();
        } else {
            ui.request_repaint_after(SAVE_DEBOUNCE - elapsed);
        }
    }

    pub(crate) fn toast_info(&mut self, text: String) {
        self.toasts.push_back(ToastMessage {
            text,
            kind: ToastKind::Info,
        });
    }

    pub(crate) fn toast_success(&mut self, text: String) {
        self.toasts.push_back(ToastMessage {
            text,
            kind: ToastKind::Success,
        });
    }

    pub(crate) fn toast_error(&mut self, text: String) {
        self.toasts.push_back(ToastMessage {
            text,
            kind: ToastKind::Error,
        });
    }

}
