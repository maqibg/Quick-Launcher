pub(super) fn spawn_builtin_item(item_id: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            keybd_event, KEYEVENTF_KEYUP, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE,
            VK_MEDIA_PREV_TRACK, VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
        };
        use windows::Win32::UI::WindowsAndMessaging::{
            SendMessageW, HWND_BROADCAST, SC_MONITORPOWER, WM_SYSCOMMAND,
        };
        let command = |program: &str, args: &[&str]| {
            std::process::Command::new(program)
                .args(args)
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string())
        };
        let send_vk = |vk: u16| {
            unsafe {
                keybd_event(vk as u8, 0, Default::default(), 0);
                keybd_event(vk as u8, 0, KEYEVENTF_KEYUP, 0);
            }
            Ok(())
        };
        let off_display = || {
            unsafe {
                let _ = SendMessageW(
                    HWND_BROADCAST,
                    WM_SYSCOMMAND,
                    Some(WPARAM(SC_MONITORPOWER as usize)),
                    Some(LPARAM(2)),
                );
            }
            Ok(())
        };
        match item_id {
            "show-desktop" => command(
                "explorer.exe",
                &["shell:::{3080F90D-D7AD-11D9-BD98-0000947B0257}"],
            ),
            "shutdown" => command("shutdown", &["/s", "/t", "0"]),
            "restart" => command("shutdown", &["/r", "/t", "0"]),
            "sleep" => command(
                "powershell.exe",
                &[
                    "-NoLogo",
                    "-NoProfile",
                    "-Command",
                    "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState('Suspend',$false,$true)",
                ],
            ),
            "hibernate" => command("shutdown", &["/h"]),
            "signout" => command("shutdown", &["/l"]),
            "lock" => command("rundll32.exe", &["user32.dll,LockWorkStation"]),
            "turn-off-display" => off_display(),
            "prevent-sleep" => command("PresentationSettings.exe", &["/start"]),
            "allow-sleep" => command("PresentationSettings.exe", &["/stop"]),
            "volume-up" => send_vk(VK_VOLUME_UP.0),
            "volume-down" => send_vk(VK_VOLUME_DOWN.0),
            "mute" => send_vk(VK_VOLUME_MUTE.0),
            "media-prev" => send_vk(VK_MEDIA_PREV_TRACK.0),
            "media-play-pause" => send_vk(VK_MEDIA_PLAY_PAUSE.0),
            "media-next" => send_vk(VK_MEDIA_NEXT_TRACK.0),
            "this-pc" => command("explorer.exe", &["shell:MyComputerFolder"]),
            "recycle-bin" => command("explorer.exe", &["shell:RecycleBinFolder"]),
            "control-panel" => command("control.exe", &[]),
            "god-mode" => command(
                "explorer.exe",
                &["shell:::{ED7BA470-8E54-465E-825C-99712043E01C}"],
            ),
            "system-config" => command("msconfig.exe", &[]),
            "env-vars" => command("rundll32.exe", &["sysdm.cpl,EditEnvironmentVariables"]),
            "network-connections" => command("control.exe", &["ncpa.cpl"]),
            "network" => command("explorer.exe", &["shell:NetworkPlacesFolder"]),
            "printers" => command("explorer.exe", &["shell:PrintersFolder"]),
            "startup-folder" => command("explorer.exe", &["shell:startup"]),
            "common-startup-folder" => command("explorer.exe", &["shell:common startup"]),
            "cmd" => command("cmd.exe", &[]),
            "powershell" => command("powershell.exe", &[]),
            "calculator" => command("calc.exe", &[]),
            "paint" => command("mspaint.exe", &[]),
            "notepad" => command("notepad.exe", &[]),
            "hosts" => command("notepad.exe", &[r"C:\Windows\System32\drivers\etc\hosts"]),
            "remote-desktop" => command("mstsc.exe", &[]),
            "volume-mixer" => command("SndVol.exe", &[]),
            "registry-editor" => command("regedit.exe", &[]),
            "group-policy" => command("mmc.exe", &["gpedit.msc"]),
            "services" => command("mmc.exe", &["services.msc"]),
            "task-scheduler" => command("mmc.exe", &["taskschd.msc"]),
            "resource-monitor" => command("resmon.exe", &[]),
            "device-manager" => command("mmc.exe", &["devmgmt.msc"]),
            "computer-management" => command("mmc.exe", &["compmgmt.msc"]),
            "event-viewer" => command("mmc.exe", &["eventvwr.msc"]),
            "user-certificates" => command("mmc.exe", &["certmgr.msc"]),
            "computer-certificates" => command("mmc.exe", &["certlm.msc"]),
            "programs-features" => command("control.exe", &["appwiz.cpl"]),
            "windows-features" => command("OptionalFeatures.exe", &[]),
            _ => Err(format!("unknown builtin item: {item_id}")),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = item_id;
        Err("builtin items are only supported on Windows".into())
    }
}
