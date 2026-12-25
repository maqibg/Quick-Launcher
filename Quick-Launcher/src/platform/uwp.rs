use crate::model::UwpAppInfo;

pub fn spawn_uwp_app(app_id: &str) -> Result<(), String> {
    let aumid = app_id.trim();
    if aumid.is_empty() {
        return Err("empty app id".into());
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer.exe")
            .arg(format!("shell:AppsFolder\\{aumid}"))
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("UWP is only supported on Windows".into())
    }
}

pub fn list_uwp_apps() -> Result<Vec<UwpAppInfo>, String> {
    #[cfg(not(target_os = "windows"))]
    {
        return Ok(Vec::new());
    }
    #[cfg(target_os = "windows")]
    {
        let script = "Get-StartApps | Sort-Object Name | Select-Object Name, AppID | ConvertTo-Json -Compress";
        let raw = powershell_json(script)?;
        let raw = raw.trim();
        if raw.is_empty() || raw == "null" {
            return Ok(Vec::new());
        }
        let value: serde_json::Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        let array = match value {
            serde_json::Value::Array(a) => a,
            serde_json::Value::Object(_) => vec![value],
            _ => Vec::new(),
        };
        let mut result = Vec::new();
        for item in array {
            let name = item
                .get("Name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let app_id = item
                .get("AppID")
                .or_else(|| item.get("AppId"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if !name.is_empty() && !app_id.is_empty() {
                result.push(UwpAppInfo { name, app_id });
            }
        }
        Ok(result)
    }
}

#[cfg(target_os = "windows")]
pub(super) fn powershell_json(script: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let prefix = concat!(
        "$ErrorActionPreference='Stop';",
        "[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false;",
        "$OutputEncoding = [Console]::OutputEncoding;",
        ""
    );
    let wrapped = format!("{prefix} {script}");
    let mut last_err = None;
    for bin in ["pwsh", "powershell"] {
        let output = std::process::Command::new(bin)
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &wrapped,
            ])
            .creation_flags(0x08000000)
            .output();
        match output {
            Ok(out) if out.status.success() => {
                return Ok(match String::from_utf8(out.stdout) {
                    Ok(s) => s,
                    Err(e) => String::from_utf8_lossy(&e.into_bytes()).to_string(),
                });
            }
            Ok(out) => last_err = Some(String::from_utf8_lossy(&out.stderr).trim().to_string()),
            Err(e) => last_err = Some(e.to_string()),
        }
    }
    Err(last_err.unwrap_or_else(|| "failed to run powershell".into()))
}
