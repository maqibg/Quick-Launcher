use super::resolve_launch_path;
use crate::model::is_special_path;
use std::path::Path;

pub fn open_url(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = url;
        Err("URL launch is only supported on Windows".into())
    }
}

pub(super) fn spawn_desktop(path: &str, args: &[String], admin: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        if admin {
            let parameters = (!args.is_empty()).then(|| quote_windows_args(args));
            return shell_execute_path(path, Some("runas"), parameters.as_deref());
        }
        if args.is_empty() {
            std::process::Command::new("explorer")
                .arg(path)
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string())
        } else {
            std::process::Command::new(path)
                .args(args)
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (path, args, admin);
        Err("Desktop launch is only supported on Windows".into())
    }
}

pub(super) fn run_script(script: &str, admin: bool) -> Result<(), String> {
    if script.trim().is_empty() {
        return Err("script is empty".into());
    }
    #[cfg(target_os = "windows")]
    {
        use base64::Engine;
        let mut bytes = Vec::with_capacity(script.len() * 2);
        for unit in script.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        let args = vec![
            "-NoLogo".to_string(),
            "-NoProfile".to_string(),
            "-ExecutionPolicy".to_string(),
            "Bypass".to_string(),
            "-EncodedCommand".to_string(),
            encoded,
        ];
        if admin {
            let parameters = quote_windows_args(&args);
            return shell_execute_path("powershell.exe", Some("runas"), Some(&parameters));
        }
        std::process::Command::new("powershell.exe")
            .args(&args)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (script, admin);
        Err("scripts are only supported on Windows".into())
    }
}

pub fn open_with_dialog(path: &str) -> Result<(), String> {
    let resolved = resolve_launch_path(path);
    if is_special_path(&resolved) {
        return Err("special path is not supported".into());
    }
    let p = Path::new(&resolved);
    if !p.exists() || p.is_dir() {
        return Err("file not found".into());
    }
    #[cfg(target_os = "windows")]
    {
        shell_execute_path(&resolved, Some("openas"), None)
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("open with is only supported on Windows".into())
    }
}

pub fn open_app_folder(path: &str) -> Result<(), String> {
    let mut raw = path.trim().to_string();
    if raw.len() >= 2
        && ((raw.starts_with('"') && raw.ends_with('"'))
            || (raw.starts_with('\'') && raw.ends_with('\'')))
    {
        raw = raw[1..raw.len() - 1].to_string();
    }
    if raw.trim().is_empty() {
        return Err("path is empty".into());
    }
    if is_special_path(&raw) {
        return Err("path has no folder".into());
    }
    let resolved = resolve_launch_path(&raw);
    let p = Path::new(&resolved);
    #[cfg(target_os = "windows")]
    {
        if p.exists() && p.is_dir() {
            return std::process::Command::new("explorer")
                .arg(&resolved)
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string());
        }
        if p.exists() {
            return std::process::Command::new("explorer")
                .arg("/select,")
                .arg(&resolved)
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string());
        }
        if let Some(parent) = p.parent() {
            return std::process::Command::new("explorer")
                .arg(parent)
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string());
        }
        Err("parent folder not found".into())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = p;
        Err("Open folder is only supported on Windows".into())
    }
}

#[cfg(target_os = "windows")]
fn quote_windows_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.chars().any(|c| c == ' ' || c == '\t' || c == '"') {
        return arg.to_string();
    }
    let mut quoted = String::from("\"");
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        match ch {
            '\\' => backslashes += 1,
            '"' => {
                quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
                quoted.push('"');
                backslashes = 0;
            }
            _ => {
                if backslashes > 0 {
                    quoted.push_str(&"\\".repeat(backslashes));
                    backslashes = 0;
                }
                quoted.push(ch);
            }
        }
    }
    if backslashes > 0 {
        quoted.push_str(&"\\".repeat(backslashes * 2));
    }
    quoted.push('"');
    quoted
}

#[cfg(target_os = "windows")]
fn quote_windows_args(args: &[String]) -> String {
    args.iter()
        .map(|a| quote_windows_arg(a))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(target_os = "windows")]
fn shell_execute_path(
    path: &str,
    verb: Option<&str>,
    parameters: Option<&str>,
) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }
    let file_w = wide(path);
    let verb_w = verb.map(wide);
    let params_w = parameters.map(wide);
    let result = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr())),
            PCWSTR(file_w.as_ptr()),
            PCWSTR(params_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr())),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err(format!("ShellExecuteW failed: {}", result.0 as isize));
    }
    Ok(())
}
