use super::make_relative_path;
use crate::model::AppEntry;
use std::path::PathBuf;

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use windows::core::PCWSTR;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
            KEY_SET_VALUE, REG_SZ,
        };
        const VALUE_NAME: &str = "Quick-Launcher CPUI";
        const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
        let subkey = wide(RUN_KEY);
        let value_name = wide(VALUE_NAME);
        let mut key = HKEY::default();
        let err = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                None,
                KEY_SET_VALUE,
                &mut key,
            )
        };
        if err.0 != 0 {
            return Err(format!("RegOpenKeyExW failed: {}", err.0));
        }
        let result = if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let command = format!("\"{}\"", exe.to_string_lossy());
            let data = wide(&command);
            let bytes = unsafe {
                std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2)
            };
            let set = unsafe {
                RegSetValueExW(
                    key,
                    PCWSTR(value_name.as_ptr()),
                    None,
                    REG_SZ,
                    Some(bytes),
                )
            };
            if set.0 == 0 {
                Ok(())
            } else {
                Err(format!("RegSetValueExW failed: {}", set.0))
            }
        } else {
            let del = unsafe { RegDeleteValueW(key, PCWSTR(value_name.as_ptr())) };
            if del.0 == 0 || del.0 == 2 {
                Ok(())
            } else {
                Err(format!("RegDeleteValueW failed: {}", del.0))
            }
        };
        unsafe {
            let _ = RegCloseKey(key);
        }
        result
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Err("autostart is only supported on Windows".into())
    }
}

#[cfg(target_os = "windows")]
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
pub fn unique_group_name(existing: &[String]) -> String {
    let mut index = existing
        .iter()
        .filter(|name| name.starts_with("Group-"))
        .count()
        + 1;
    loop {
        let candidate = format!("Group-{index}");
        if !existing.iter().any(|name| name == &candidate) {
            return candidate;
        }
        index += 1;
    }
}

pub fn add_files_to_group(
    groups: &mut [crate::model::Group],
    target_group: &str,
    paths: &[PathBuf],
    insert_at: Option<usize>,
    relative: bool,
) -> usize {
    let Some(group) = groups.iter_mut().find(|g| g.id == target_group) else {
        return 0;
    };
    let existing: std::collections::HashSet<String> =
        group.apps.iter().map(|a| a.path.clone()).collect();
    let mut added = Vec::new();
    for path in paths {
        let raw = path.to_string_lossy().to_string();
        if raw.trim().is_empty() || existing.contains(&raw) {
            continue;
        }
        let stored = if relative {
            make_relative_path(&raw)
        } else {
            raw.clone()
        };
        if group.apps.iter().any(|a| a.path == stored) {
            continue;
        }
        let name = crate::model::suggest_app_name(&raw);
        added.push(AppEntry::new_desktop(name, stored));
    }
    let count = added.len();
    if count == 0 {
        return 0;
    }
    match insert_at {
        Some(index) => {
            let at = index.min(group.apps.len());
            group.apps.splice(at..at, added);
        }
        None => group.apps.extend(added),
    }
    count
}
