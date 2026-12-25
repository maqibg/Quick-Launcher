mod builtin;
mod integration;
mod launch;
mod uwp;

pub use integration::{add_files_to_group, set_autostart, unique_group_name};
pub use launch::{open_app_folder, open_with_dialog};
pub use uwp::{list_uwp_apps, spawn_uwp_app};

use builtin::spawn_builtin_item;
use launch::{open_url, run_script, spawn_desktop};
use crate::model::{entry_kind, is_special_path, parse_args, uwp_aumid, AppEntry, EntryKind};
use std::path::{Component, Path, PathBuf};

pub fn app_base_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
}

pub fn system_language() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Globalization::GetUserDefaultLocaleName;
        let mut buf = [0u16; 85];
        let len = unsafe { GetUserDefaultLocaleName(&mut buf) };
        if len > 0 {
            let end = (len as usize).saturating_sub(1).min(buf.len());
            let locale = String::from_utf16_lossy(&buf[..end]);
            if locale.to_ascii_lowercase().starts_with("zh") {
                return "zh-CN";
            }
            return "en";
        }
    }
    "en"
}

pub fn resolve_launch_path(path: &str) -> String {
    if path.trim().is_empty() || is_special_path(path) {
        return path.to_string();
    }
    let p = Path::new(path);
    if p.is_absolute() {
        return path.to_string();
    }
    if let Some(base) = app_base_dir() {
        return base.join(p).to_string_lossy().to_string();
    }
    path.to_string()
}

pub fn make_relative_path(path: &str) -> String {
    if path.trim().is_empty() || is_special_path(path) {
        return path.to_string();
    }
    let p = Path::new(path);
    if !p.is_absolute() {
        return path.to_string();
    }
    let Some(base) = app_base_dir() else {
        return path.to_string();
    };
    relative_path(p, &base)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

fn relative_path(path: &Path, base: &Path) -> Option<PathBuf> {
    let path_components: Vec<_> = path.components().collect();
    let base_components: Vec<_> = base.components().collect();
    if path_components.is_empty() || base_components.is_empty() {
        return None;
    }
    if let (
        Some(Component::Prefix(p1)),
        Some(Component::Prefix(p2)),
    ) = (path_components.first(), base_components.first())
    {
        if p1.kind() != p2.kind() {
            return None;
        }
    }
    let mut idx = 0;
    while idx < path_components.len()
        && idx < base_components.len()
        && path_components[idx] == base_components[idx]
    {
        idx += 1;
    }
    let mut rel = PathBuf::new();
    for _ in idx..base_components.len() {
        rel.push("..");
    }
    for comp in &path_components[idx..] {
        rel.push(comp.as_os_str());
    }
    if rel.as_os_str().is_empty() {
        rel.push(".");
    }
    Some(rel)
}

pub fn validate_path(path: &str) -> bool {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return false;
    }
    if is_special_path(trimmed) {
        return true;
    }
    Path::new(&resolve_launch_path(trimmed)).exists()
}

pub fn launch_entry(entry: &AppEntry, force_admin: Option<bool>) -> Result<(), String> {
    let kind = entry_kind(&entry.path);
    let admin = force_admin.unwrap_or(entry.run_as_admin) && kind != EntryKind::Builtin;
    match kind {
        EntryKind::Uwp => {
            if admin {
                return Err("error.adminRunUnsupported".into());
            }
            spawn_uwp_app(uwp_aumid(&entry.path))
        }
        EntryKind::Url => {
            let target = entry
                .path
                .strip_prefix(crate::model::URL_PREFIX)
                .unwrap_or(&entry.path);
            open_url(target)
        }
        EntryKind::Script => {
            let script = entry.content.as_deref().unwrap_or("");
            run_script(script, admin)
        }
        EntryKind::Builtin => {
            let id = entry
                .path
                .strip_prefix(crate::model::BUILTIN_PREFIX)
                .unwrap_or("");
            spawn_builtin_item(id)
        }
        EntryKind::Desktop => {
            let resolved = resolve_launch_path(&entry.path);
            let args = parse_args(entry.args.as_deref().unwrap_or("").trim());
            spawn_desktop(&resolved, &args, admin)
        }
    }
}
