use cpui::Bitmap;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct IconKey {
    pub path: String,
    pub size: u32,
}

fn cache_file(cache_dir: &Path, key: &IconKey) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(format!("{}:{}", key.path, key.size).as_bytes());
    let digest = hex::encode(hasher.finalize());
    cache_dir.join(format!("{digest}.rgba"))
}

fn read_cache(cache_dir: &Path, key: &IconKey) -> Option<Bitmap> {
    let bytes = std::fs::read(cache_file(cache_dir, key)).ok()?;
    if bytes.len() < 8 {
        return None;
    }
    let width = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
    let height = u32::from_le_bytes(bytes[4..8].try_into().ok()?);
    let expected = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if width == 0 || height == 0 || width > 1024 || height > 1024 || bytes.len() != expected + 8 {
        return None;
    }
    Bitmap::from_rgba(width, height, bytes[8..].to_vec())
}

fn write_cache(cache_dir: &Path, key: &IconKey, width: u32, height: u32, rgba: &[u8]) {
    if std::fs::create_dir_all(cache_dir).is_err() {
        return;
    }
    let mut bytes = Vec::with_capacity(8 + rgba.len());
    bytes.extend_from_slice(&width.to_le_bytes());
    bytes.extend_from_slice(&height.to_le_bytes());
    bytes.extend_from_slice(rgba);
    let path = cache_file(cache_dir, key);
    let tmp = path.with_extension(format!("rgba.tmp{}", std::process::id()));
    if std::fs::write(&tmp, &bytes).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
        if !path.exists() {
            let _ = std::fs::write(&path, &bytes);
        }
    }
}

/// Loads an icon from the disk cache or extracts it from Windows, returning a ready-to-draw
/// bitmap. The disk cache stores raw RGBA with a tiny header, avoiding PNG/base64 work on the UI
/// path altogether.
pub fn load_icon_cached(cache_dir: &Path, raw_path: &str, size: u32) -> Option<Bitmap> {
    #[cfg(target_os = "windows")]
    let lookup = resolve_icon_lookup_path(raw_path);
    #[cfg(not(target_os = "windows"))]
    let lookup = raw_path.to_string();
    let key = IconKey {
        path: lookup.clone(),
        size,
    };
    if let Some(bitmap) = read_cache(cache_dir, &key) {
        return Some(bitmap);
    }
    #[cfg(target_os = "windows")]
    {
        let (width, height, rgba) = extract_icon_windows(&lookup, size).ok()?;
        write_cache(cache_dir, &key, width, height, &rgba);
        Bitmap::from_rgba(width, height, rgba)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (cache_dir, raw_path, size);
        None
    }
}

#[cfg(target_os = "windows")]
fn resolve_icon_lookup_path(path: &str) -> String {
    let lower = path.trim().to_ascii_lowercase();
    if let Some(item_id) = lower.strip_prefix("builtin:") {
        return builtin_icon_source(item_id);
    }
    path.to_string()
}

#[cfg(target_os = "windows")]
mod gdi_guards {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{DeleteObject, ReleaseDC, HBITMAP, HDC};
    use windows::Win32::System::Com::CoUninitialize;
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};

    pub struct HiconGuard(pub HICON);
    impl Drop for HiconGuard {
        fn drop(&mut self) {
            if !self.0 .0.is_null() {
                unsafe {
                    let _ = DestroyIcon(self.0);
                }
            }
        }
    }

    pub struct HbitmapGuard(pub HBITMAP);
    impl Drop for HbitmapGuard {
        fn drop(&mut self) {
            if !self.0 .0.is_null() {
                unsafe {
                    let _ = DeleteObject(self.0.into());
                }
            }
        }
    }

    pub struct HdcGuard {
        pub hdc: HDC,
        pub hwnd: Option<HWND>,
    }
    impl Drop for HdcGuard {
        fn drop(&mut self) {
            if !self.hdc.0.is_null() {
                unsafe {
                    let _ = ReleaseDC(self.hwnd, self.hdc);
                }
            }
        }
    }

    pub struct CoGuard(pub bool);
    impl Drop for CoGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe {
                    CoUninitialize();
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn system32_path(relative: &str) -> String {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    PathBuf::from(windir)
        .join("System32")
        .join(relative)
        .to_string_lossy()
        .to_string()
}

#[cfg(target_os = "windows")]
fn windir_path(relative: &str) -> String {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    PathBuf::from(windir)
        .join(relative)
        .to_string_lossy()
        .to_string()
}

#[cfg(target_os = "windows")]
fn resource_icon_path(relative: &str, index: i32) -> String {
    format!("resource:{},{}", windir_path(relative), index)
}

#[cfg(target_os = "windows")]
fn builtin_icon_source(item_id: &str) -> String {
    match item_id {
        "show-desktop" => resource_icon_path("System32\\imageres.dll", -109),
        "shutdown" | "restart" | "hibernate" | "signout" => system32_path("shutdown.exe"),
        "turn-off-display" => system32_path("DisplaySwitch.exe"),
        "sleep" => system32_path("powercfg.cpl"),
        "prevent-sleep" | "allow-sleep" => system32_path("PresentationSettings.exe"),
        "lock" => "stock:47".to_string(),
        "volume-up" | "volume-down" | "mute" | "volume-mixer" => system32_path("SndVol.exe"),
        "media-prev" | "media-play-pause" | "media-next" => "stock:2".to_string(),
        "this-pc" => "stock:94".to_string(),
        "recycle-bin" => "stock:31".to_string(),
        "control-panel" => "shell:ControlPanelFolder".to_string(),
        "god-mode" => "shell:::{ED7BA470-8E54-465E-825C-99712043E01C}".to_string(),
        "system-config" => system32_path("msconfig.exe"),
        "env-vars" => system32_path("SystemPropertiesAdvanced.exe"),
        "network-connections" => system32_path("ncpa.cpl"),
        "network" => "shell:NetworkPlacesFolder".to_string(),
        "printers" => "shell:PrintersFolder".to_string(),
        "startup-folder" => "shell:startup".to_string(),
        "common-startup-folder" => "shell:common startup".to_string(),
        "cmd" => system32_path("cmd.exe"),
        "powershell" => system32_path("WindowsPowerShell\\v1.0\\powershell.exe"),
        "calculator" => system32_path("calc.exe"),
        "paint" => std::env::var("LOCALAPPDATA")
            .map(|base| {
                PathBuf::from(base)
                    .join("Microsoft\\WindowsApps\\mspaint.exe")
                    .to_string_lossy()
                    .to_string()
            })
            .unwrap_or_else(|_| "stock:2".to_string()),
        "notepad" => system32_path("notepad.exe"),
        "hosts" => system32_path("notepad.exe"),
        "remote-desktop" => system32_path("mstsc.exe"),
        "registry-editor" => windir_path("regedit.exe"),
        "group-policy" => system32_path("mmc.exe"),
        "services" => system32_path("mmc.exe"),
        "task-scheduler" => system32_path("mmc.exe"),
        "resource-monitor" => system32_path("resmon.exe"),
        "device-manager" => system32_path("mmc.exe"),
        "event-viewer" => system32_path("mmc.exe"),
        "computer-management" => system32_path("mmc.exe"),
        "user-certificates" => system32_path("mmc.exe"),
        "computer-certificates" => system32_path("mmc.exe"),
        "programs-features" => system32_path("appwiz.cpl"),
        "windows-features" => system32_path("OptionalFeatures.exe"),
        _ => "stock:2".to_string(),
    }
}

#[cfg(target_os = "windows")]
fn hbitmap_to_rgba(
    color: windows::Win32::Graphics::Gdi::HBITMAP,
) -> Result<(u32, u32, Vec<u8>), String> {
    use gdi_guards::HdcGuard;
    use windows::Win32::Graphics::Gdi::{
        GetDC, GetDIBits, GetObjectW, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    if color.0.is_null() {
        return Err("null bitmap".into());
    }
    let mut bm = BITMAP::default();
    let got = unsafe {
        GetObjectW(
            color.into(),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut _ as *mut _),
        )
    };
    if got == 0 {
        return Err("GetObjectW failed".into());
    }
    let width = bm.bmWidth.max(0) as i32;
    let height = bm.bmHeight.max(0) as i32;
    if width == 0 || height == 0 {
        return Err("invalid bitmap size".into());
    }
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0 as u32,
            biSizeImage: (width * height * 4) as u32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bgra = vec![0u8; (width * height * 4) as usize];
    let hdc = unsafe { GetDC(None) };
    let _hdc_guard = HdcGuard { hdc, hwnd: None };
    let scan_lines = unsafe {
        GetDIBits(
            hdc,
            color,
            0,
            height as u32,
            Some(bgra.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    if scan_lines == 0 {
        return Err("GetDIBits failed".into());
    }
    for px in bgra.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    Ok((width as u32, height as u32, bgra))
}

#[cfg(target_os = "windows")]
fn hicon_to_rgba(
    icon: windows::Win32::UI::WindowsAndMessaging::HICON,
) -> Result<(u32, u32, Vec<u8>), String> {
    use gdi_guards::HbitmapGuard;
    use windows::Win32::UI::WindowsAndMessaging::{GetIconInfo, ICONINFO};
    if icon.0.is_null() {
        return Err("null icon".into());
    }
    let mut info = ICONINFO::default();
    unsafe { GetIconInfo(icon, &mut info) }.map_err(|e| e.to_string())?;
    let _mask_guard = HbitmapGuard(info.hbmMask);
    let _color_guard = HbitmapGuard(info.hbmColor);
    if info.hbmColor.0.is_null() {
        return Err("no color bitmap".into());
    }
    hbitmap_to_rgba(info.hbmColor)
}

#[cfg(target_os = "windows")]
fn shell_item_icon(path: &str, size: u32) -> Result<(u32, u32, Vec<u8>), String> {
    use gdi_guards::{CoGuard, HbitmapGuard};
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::System::Com::{CoInitializeEx, IBindCtx, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
    };
    let mut wide: Vec<u16> = path.encode_utf16().collect();
    wide.push(0);
    let co = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let _co_guard = CoGuard(co.is_ok());
    let factory: IShellItemImageFactory = unsafe {
        SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None::<&IBindCtx>)
            .map_err(|e| e.to_string())?
    };
    let hbmp = unsafe {
        factory
            .GetImage(
                SIZE {
                    cx: size as i32,
                    cy: size as i32,
                },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
            .map_err(|e| e.to_string())?
    };
    let _guard = HbitmapGuard(hbmp);
    hbitmap_to_rgba(hbmp)
}

#[cfg(target_os = "windows")]
fn stock_icon(stock_id: i32, size: u32) -> Result<(u32, u32, Vec<u8>), String> {
    use gdi_guards::HiconGuard;
    use windows::Win32::UI::Shell::{
        SHGetStockIconInfo, SHGSI_ICON, SHGSI_LARGEICON, SHGSI_SMALLICON, SHSTOCKICONID,
        SHSTOCKICONINFO,
    };
    let mut info = SHSTOCKICONINFO::default();
    info.cbSize = std::mem::size_of::<SHSTOCKICONINFO>() as u32;
    let flags = if size <= 16 {
        SHGSI_ICON | SHGSI_SMALLICON
    } else {
        SHGSI_ICON | SHGSI_LARGEICON
    };
    unsafe { SHGetStockIconInfo(SHSTOCKICONID(stock_id), flags, &mut info) }
        .map_err(|e| e.to_string())?;
    let _guard = HiconGuard(info.hIcon);
    hicon_to_rgba(info.hIcon)
}

#[cfg(target_os = "windows")]
fn resource_icon(resource_path: &str, size: u32) -> Result<(u32, u32, Vec<u8>), String> {
    use gdi_guards::HiconGuard;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ExtractIconExW;
    use windows::Win32::UI::WindowsAndMessaging::HICON;
    let (module_path, raw_index) = resource_path
        .rsplit_once(',')
        .ok_or_else(|| "invalid resource icon path".to_string())?;
    let index = raw_index.parse::<i32>().map_err(|e| e.to_string())?;
    let mut wide: Vec<u16> = module_path.encode_utf16().collect();
    wide.push(0);
    let mut large = [HICON::default(); 1];
    let mut small = [HICON::default(); 1];
    let extracted = unsafe {
        ExtractIconExW(
            PCWSTR(wide.as_ptr()),
            index,
            if size > 16 {
                Some(large.as_mut_ptr())
            } else {
                None
            },
            if size <= 16 {
                Some(small.as_mut_ptr())
            } else {
                None
            },
            1,
        )
    };
    if extracted == 0 {
        return Err("resource icon not found".into());
    }
    let icon = if size > 16 { large[0] } else { small[0] };
    if icon.0.is_null() {
        return Err("resource icon handle is null".into());
    }
    let _guard = HiconGuard(icon);
    hicon_to_rgba(icon)
}

#[cfg(target_os = "windows")]
fn extract_icon_windows(path: &str, size: u32) -> Result<(u32, u32, Vec<u8>), String> {
    use gdi_guards::HiconGuard;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
    use windows::Win32::UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_SMALLICON,
    };
    let lower = path.trim().to_ascii_lowercase();
    if let Some(item_id) = lower.strip_prefix("builtin:") {
        return extract_icon_windows(&builtin_icon_source(item_id), size);
    }
    if let Some(stock_id) = lower.strip_prefix("stock:") {
        let stock_id = stock_id.parse::<i32>().map_err(|e| e.to_string())?;
        return stock_icon(stock_id, size);
    }
    if let Some(resource_path) = path.strip_prefix("resource:") {
        return resource_icon(resource_path, size);
    }
    if lower.starts_with("shell:") || path.starts_with("::{") {
        return shell_item_icon(path, size);
    }
    let path_obj = Path::new(path);
    if path_obj.exists() {
        if let Ok(icon) = shell_item_icon(path, size) {
            return Ok(icon);
        }
    }
    let mut wide: Vec<u16> = path.encode_utf16().collect();
    wide.push(0);
    let mut info = SHFILEINFOW::default();
    let flags = if size > 16 {
        SHGFI_ICON | SHGFI_LARGEICON
    } else {
        SHGFI_ICON | SHGFI_SMALLICON
    };
    let res = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        )
    };
    if res == 0 || info.hIcon.0.is_null() {
        return Err("icon not found".into());
    }
    let _guard = HiconGuard(info.hIcon);
    hicon_to_rgba(info.hIcon)
}

pub fn icon_cache_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("icon-cache")
}

pub fn pick_icon_size(display_logical: f32, scale_factor: f32) -> u32 {
    let physical = (display_logical.max(16.0) * scale_factor.max(1.0)).ceil() as u32;
    const BUCKETS: &[u32] = &[24, 32, 48, 64, 96, 128, 192, 256];
    BUCKETS
        .iter()
        .copied()
        .find(|&bucket| bucket >= physical)
        .unwrap_or(256)
}
