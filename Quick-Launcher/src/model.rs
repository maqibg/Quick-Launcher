use serde::{Deserialize, Serialize};
use std::time::SystemTime;

pub const APP_VERSION: u32 = 1;
pub const INVALID_GROUP_ID: &str = "__invalid__";
pub const URL_PREFIX: &str = "url:";
pub const SCRIPT_PREFIX: &str = "script:";
pub const BUILTIN_PREFIX: &str = "builtin:";
pub const UWP_PREFIX: &str = "uwp:";

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct UiSettings {
    pub language: String,
    pub card_width: u32,
    pub card_height: u32,
    pub card_mask_opacity: u32,
    pub control_mask_opacity: u32,
    pub toggle_hotkey: String,
    pub theme: String,
    pub sidebar_width: u32,
    pub font_family: String,
    pub font_color: String,
    pub font_size: u32,
    pub card_font_size: u32,
    pub card_icon_scale: u32,
    pub dbl_click_blank_to_hide: bool,
    pub always_on_top: bool,
    pub hide_on_startup: bool,
    pub use_relative_path: bool,
    pub enable_group_drag_sort: bool,
    pub auto_start: bool,
    pub custom_background_enabled: bool,
    pub custom_background_path: String,
    pub custom_background_blur: u32,
    pub custom_background_scale_x: u32,
    pub custom_background_scale_y: u32,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            language: String::new(),
            card_width: 150,
            card_height: 90,
            card_mask_opacity: 100,
            control_mask_opacity: 100,
            toggle_hotkey: String::new(),
            theme: "dark".into(),
            sidebar_width: 160,
            font_family: "maye".into(),
            font_color: String::new(),
            font_size: 13,
            card_font_size: 11,
            card_icon_scale: 50,
            dbl_click_blank_to_hide: true,
            always_on_top: true,
            hide_on_startup: false,
            use_relative_path: false,
            enable_group_drag_sort: true,
            auto_start: false,
            custom_background_enabled: false,
            custom_background_path: String::new(),
            custom_background_blur: 12,
            custom_background_scale_x: 100,
            custom_background_scale_y: 100,
        }
    }
}

impl UiSettings {
    pub fn normalize(&mut self) {
        self.language = normalize_language(&self.language);
        self.theme = if self.theme.eq_ignore_ascii_case("light") {
            "light".into()
        } else {
            "dark".into()
        };
        self.card_width = self.card_width.clamp(50, 480);
        self.card_height = self.card_height.clamp(40, 360);
        self.card_mask_opacity = self.card_mask_opacity.min(200);
        self.control_mask_opacity = self.control_mask_opacity.min(200);
        self.sidebar_width = self.sidebar_width.clamp(160, 320);
        self.font_family = if self.font_family.trim().is_empty() {
            "system".into()
        } else {
            self.font_family.trim().to_ascii_lowercase()
        };
        self.font_color = normalize_font_color(&self.font_color).unwrap_or_default();
        self.font_size = self.font_size.clamp(10, 22);
        self.card_font_size = self.card_font_size.clamp(9, 18);
        self.card_icon_scale = self
            .card_icon_scale
            .clamp(16, icon_scale_max(self.card_width, self.card_height).max(16));
        self.custom_background_blur = self.custom_background_blur.min(40);
        self.custom_background_scale_x = self.custom_background_scale_x.clamp(50, 200);
        self.custom_background_scale_y = self.custom_background_scale_y.clamp(50, 200);
        self.toggle_hotkey = self.toggle_hotkey.trim().to_ascii_lowercase();
    }

    pub fn is_light(&self) -> bool {
        self.theme == "light"
    }

    pub fn clamp_icon_to_card(&mut self) {
        self.card_icon_scale = self
            .card_icon_scale
            .clamp(16, icon_scale_max(self.card_width, self.card_height).max(16));
    }

    pub fn has_custom_background(&self) -> bool {
        self.custom_background_enabled && !self.custom_background_path.trim().is_empty()
    }
}

pub fn icon_scale_max(card_width: u32, card_height: u32) -> u32 {
    (card_width.min(card_height) as f32 * 0.82).round() as u32
}

pub fn normalize_language(value: &str) -> String {
    let raw = value.trim().to_ascii_lowercase();
    if raw.is_empty() {
        return String::new();
    }
    if raw == "en" || raw.starts_with("en-") {
        "en".into()
    } else if raw == "zh" || raw == "zh-cn" || raw.starts_with("zh-") {
        "zh-CN".into()
    } else {
        "en".into()
    }
}

pub fn normalize_font_color(value: &str) -> Option<String> {
    let raw = value.trim().to_ascii_lowercase();
    if raw.is_empty() {
        return Some(String::new());
    }
    let hex = raw.strip_prefix('#')?;
    let expanded = match hex.len() {
        3 => {
            let b = hex.as_bytes();
            format!(
                "#{}{}{}{}{}{}",
                b[0] as char,
                b[0] as char,
                b[1] as char,
                b[1] as char,
                b[2] as char,
                b[2] as char
            )
        }
        6 => {
            if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            format!("#{hex}")
        }
        _ => return None,
    };
    Some(expanded)
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    pub args: Option<String>,
    pub run_as_admin: bool,
    pub keywords: Option<String>,
    pub note: Option<String>,
    pub content: Option<String>,
    pub icon: Option<String>,
    #[serde(default = "now_ms")]
    pub added_at: i64,
}

impl AppEntry {
    pub fn new_desktop(name: String, path: String) -> Self {
        Self {
            id: new_id(),
            name,
            path,
            run_as_admin: false,
            added_at: now_ms(),
            ..Self::default()
        }
    }

    pub fn new_url(name: String, target: String, keywords: String, note: String) -> Self {
        Self {
            id: new_id(),
            name,
            path: format!("{URL_PREFIX}{target}"),
            keywords: non_empty(keywords),
            note: non_empty(note),
            added_at: now_ms(),
            ..Self::default()
        }
    }

    pub fn new_script(
        name: String,
        content: String,
        keywords: String,
        note: String,
    ) -> Self {
        Self {
            id: new_id(),
            name,
            path: format!("{SCRIPT_PREFIX}{}", new_id()),
            keywords: non_empty(keywords),
            note: non_empty(note),
            content: Some(content),
            added_at: now_ms(),
            ..Self::default()
        }
    }

    pub fn new_builtin(name: String, id: &str, note: String) -> Self {
        Self {
            id: new_id(),
            name,
            path: format!("{BUILTIN_PREFIX}{id}"),
            note: non_empty(note),
            added_at: now_ms(),
            ..Self::default()
        }
    }

    pub fn new_uwp(name: String, app_id: &str) -> Self {
        Self {
            id: new_id(),
            name,
            path: format!("{UWP_PREFIX}{app_id}"),
            added_at: now_ms(),
            ..Self::default()
        }
    }

    pub fn searchable_lower(&self) -> String {
        format!(
            "{} {}",
            self.name.to_lowercase(),
            self.keywords.as_deref().unwrap_or("").to_lowercase()
        )
        .trim()
        .to_string()
    }
}

pub fn non_empty(value: String) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    pub name: String,
    pub apps: Vec<AppEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LauncherState {
    pub version: u32,
    pub active_group_id: String,
    pub groups: Vec<Group>,
    pub settings: UiSettings,
}

impl Default for LauncherState {
    fn default() -> Self {
        let groups = vec![
            Group {
                id: new_id(),
                name: "Group-1".into(),
                apps: Vec::new(),
            },
            Group {
                id: new_id(),
                name: "reverse".into(),
                apps: Vec::new(),
            },
            Group {
                id: new_id(),
                name: "pentest".into(),
                apps: Vec::new(),
            },
        ];
        Self {
            version: APP_VERSION,
            active_group_id: groups[0].id.clone(),
            groups,
            settings: UiSettings::default(),
        }
    }
}

impl LauncherState {
    pub fn normalize(&mut self) {
        self.version = APP_VERSION;
        self.settings.normalize();
        for group in &mut self.groups {
            if group.id.trim().is_empty() {
                group.id = new_id();
            }
            for app in &mut group.apps {
                if app.id.trim().is_empty() {
                    app.id = new_id();
                }
                if app.added_at <= 0 {
                    app.added_at = now_ms();
                }
            }
        }
        if self.groups.is_empty() {
            let group = Group {
                id: new_id(),
                name: "Group-1".into(),
                apps: Vec::new(),
            };
            self.active_group_id = group.id.clone();
            self.groups.push(group);
        } else if self.active_group_id != INVALID_GROUP_ID
            && !self.groups.iter().any(|g| g.id == self.active_group_id)
        {
            self.active_group_id = self.groups[0].id.clone();
        }
    }

    pub fn app_location(&self, app_id: &str) -> Option<(usize, usize)> {
        for (gi, group) in self.groups.iter().enumerate() {
            if let Some(ai) = group.apps.iter().position(|a| a.id == app_id) {
                return Some((gi, ai));
            }
        }
        None
    }

    pub fn app_location_in_group(&self, group_id: &str, app_id: &str) -> Option<usize> {
        self.groups
            .iter()
            .find(|g| g.id == group_id)?
            .apps
            .iter()
            .position(|a| a.id == app_id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Desktop,
    Uwp,
    Url,
    Script,
    Builtin,
}

pub fn entry_kind(path: &str) -> EntryKind {
    let raw = path.trim().to_ascii_lowercase();
    if raw.starts_with(UWP_PREFIX) {
        EntryKind::Uwp
    } else if raw.starts_with(URL_PREFIX) {
        EntryKind::Url
    } else if raw.starts_with(SCRIPT_PREFIX) {
        EntryKind::Script
    } else if raw.starts_with(BUILTIN_PREFIX) {
        EntryKind::Builtin
    } else {
        EntryKind::Desktop
    }
}

pub fn is_special_path(path: &str) -> bool {
    let lower = path.trim().to_ascii_lowercase();
    lower.starts_with("shell:")
        || lower.starts_with(UWP_PREFIX)
        || lower.starts_with(URL_PREFIX)
        || lower.starts_with(SCRIPT_PREFIX)
        || lower.starts_with(BUILTIN_PREFIX)
}

pub fn url_target(path: &str) -> &str {
    path.strip_prefix(URL_PREFIX).unwrap_or(path)
}

pub fn builtin_id(path: &str) -> Option<&str> {
    path.strip_prefix(BUILTIN_PREFIX)
}

pub fn uwp_aumid(path: &str) -> &str {
    path.strip_prefix(UWP_PREFIX).unwrap_or(path)
}

pub fn suggest_app_name(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    let base = normalized.rsplit('/').next().unwrap_or(path);
    match base.rfind('.') {
        Some(pos) if pos > 0 => base[..pos].to_string(),
        _ => base.to_string(),
    }
}

/// Splits a command-line argument string using the same simple escaping rules as the
/// original launcher: whitespace separates arguments, quotes group text and `\` escapes the
/// next character.
pub fn parse_args(input: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut escaping = false;
    for ch in input.chars() {
        if escaping {
            current.push(ch);
            escaping = false;
            continue;
        }
        if ch == '\\' {
            escaping = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
            continue;
        }
        if !in_quotes && ch.is_whitespace() {
            if !current.is_empty() {
                result.push(std::mem::take(&mut current));
            }
            continue;
        }
        current.push(ch);
    }
    if !current.is_empty() {
        result.push(current);
    }
    result
}

#[derive(Clone, Debug)]
pub struct UwpAppInfo {
    pub name: String,
    pub app_id: String,
}
