pub struct BuiltinItem {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub icon_text: &'static str,
    pub color_start: u32,
    pub color_end: u32,
}

macro_rules! item {
    ($id:literal, $name:literal, $desc:literal, $icon:literal, $start:expr, $end:expr) => {
        BuiltinItem {
            id: $id,
            name: $name,
            description: $desc,
            icon_text: $icon,
            color_start: $start,
            color_end: $end,
        }
    };
}

const BLUE: (u32, u32) = (0x4a90e2, 0x2757c7);
const CYAN: (u32, u32) = (0x38bdf8, 0x0f766e);
const SLATE: (u32, u32) = (0x64748b, 0x334155);
const DARK: (u32, u32) = (0x6b7280, 0x111827);

pub static BUILTIN_ITEMS: &[BuiltinItem] = &[
    item!("show-desktop", "回到桌面", "打开桌面", "DS", CYAN.0, CYAN.1),
    item!("shutdown", "关机", "立即关闭 Windows", "P", BLUE.0, BLUE.1),
    item!("restart", "重启", "立即重启 Windows", "R", BLUE.0, BLUE.1),
    item!("sleep", "休眠", "进入睡眠状态", "Z", BLUE.0, BLUE.1),
    item!("hibernate", "睡眠", "进入休眠状态", "H", BLUE.0, BLUE.1),
    item!("signout", "注销", "注销当前用户", "O", BLUE.0, BLUE.1),
    item!("lock", "锁屏", "锁定当前桌面", "L", BLUE.0, BLUE.1),
    item!("turn-off-display", "关闭显示器", "立即关闭显示器", "D", BLUE.0, BLUE.1),
    item!("prevent-sleep", "禁止息屏", "开启演示模式，阻止息屏", "NS", BLUE.0, BLUE.1),
    item!("allow-sleep", "允许息屏", "关闭演示模式，恢复息屏", "AS", BLUE.0, BLUE.1),
    item!("volume-up", "音量+", "提高系统音量", "V+", BLUE.0, BLUE.1),
    item!("volume-down", "音量-", "降低系统音量", "V-", BLUE.0, BLUE.1),
    item!("mute", "静音", "切换系统静音", "M", BLUE.0, BLUE.1),
    item!("media-prev", "上一首", "发送媒体上一首按键", "|<", BLUE.0, BLUE.1),
    item!("media-play-pause", "播放暂停", "发送媒体播放暂停按键", ">|", BLUE.0, BLUE.1),
    item!("media-next", "下一首", "发送媒体下一首按键", ">|", BLUE.0, BLUE.1),
    item!("this-pc", "此电脑", "打开此电脑", "PC", CYAN.0, CYAN.1),
    item!("recycle-bin", "回收站", "打开回收站", "RB", CYAN.0, CYAN.1),
    item!("control-panel", "控制面板", "打开控制面板", "CP", CYAN.0, CYAN.1),
    item!("god-mode", "上帝模式", "打开 God Mode", "GM", CYAN.0, CYAN.1),
    item!("system-config", "系统配置", "打开系统配置", "MC", CYAN.0, CYAN.1),
    item!("env-vars", "环境变量", "打开环境变量设置", "EV", CYAN.0, CYAN.1),
    item!("network-connections", "网络连接", "打开网络连接", "NC", CYAN.0, CYAN.1),
    item!("network", "网络", "打开网络", "NW", CYAN.0, CYAN.1),
    item!("printers", "打印机", "打开打印机文件夹", "PR", CYAN.0, CYAN.1),
    item!("startup-folder", "启动目录", "打开启动文件夹", "ST", CYAN.0, CYAN.1),
    item!("common-startup-folder", "系统启动目录", "打开公共启动文件夹", "CS", CYAN.0, CYAN.1),
    item!("cmd", "命令提示符", "打开 cmd", "C", DARK.0, DARK.1),
    item!("powershell", "PowerShell", "打开 PowerShell", "PS", DARK.0, DARK.1),
    item!("calculator", "计算器", "打开计算器", "=", SLATE.0, SLATE.1),
    item!("paint", "画板", "打开画板", "PT", SLATE.0, SLATE.1),
    item!("notepad", "记事本", "打开记事本", "N", SLATE.0, SLATE.1),
    item!("hosts", "Hosts", "打开 hosts 文件", "HT", SLATE.0, SLATE.1),
    item!("remote-desktop", "远程桌面", "打开远程桌面连接", "RD", SLATE.0, SLATE.1),
    item!("volume-mixer", "音量合成器", "打开音量合成器", "VM", SLATE.0, SLATE.1),
    item!("registry-editor", "注册表编辑器", "打开注册表编辑器", "RE", SLATE.0, SLATE.1),
    item!("group-policy", "组策略", "打开本地组策略编辑器", "GP", SLATE.0, SLATE.1),
    item!("services", "服务", "打开服务管理器", "SV", SLATE.0, SLATE.1),
    item!("task-scheduler", "任务计划", "打开任务计划程序", "TS", SLATE.0, SLATE.1),
    item!("resource-monitor", "资源监视器", "打开资源监视器", "RM", SLATE.0, SLATE.1),
    item!("device-manager", "设备管理器", "打开设备管理器", "DM", SLATE.0, SLATE.1),
    item!("computer-management", "计算机管理", "打开计算机管理", "CM", SLATE.0, SLATE.1),
    item!("event-viewer", "事件查看器", "打开事件查看器", "ET", SLATE.0, SLATE.1),
    item!("user-certificates", "用户证书", "打开当前用户证书管理器", "UC", SLATE.0, SLATE.1),
    item!("computer-certificates", "计算机证书", "打开计算机证书管理器", "CC", SLATE.0, SLATE.1),
    item!("programs-features", "程序和功能", "打开程序和功能", "PF", SLATE.0, SLATE.1),
    item!("windows-features", "Windows 功能", "启用或关闭 Windows 功能", "WF", SLATE.0, SLATE.1),
];

pub fn find_builtin(id: &str) -> Option<&'static BuiltinItem> {
    BUILTIN_ITEMS.iter().find(|item| item.id == id)
}
