# Quick-Launcher（CPUI 原生版）

这是 `my-quickstart` 中 Quick-Launcher 的独立原生重写：保留原有功能与视觉风格，改用 **Rust + CPUI 0.4.3** 直接绘制界面，不再依赖 Tauri、Vue、WebView2 或前端资源。

项目完全位于 `Quick-Launcher/` 目录，原根目录工程保持不动，可独立构建运行。

## 功能

- **多类型条目**：桌面程序/快捷方式/文件、UWP 与开始菜单应用、URL、PowerShell 脚本、47 个 Windows 内置操作。
- **分组与搜索**：跨分组关键词搜索，中文/英文界面，搜索快捷键 `Ctrl+F`，`Esc` 清空搜索或取消选择。
- **拖放管理**：外部文件拖入分组或指定位置；卡片组内排序、跨组移动；侧边栏分组拖拽排序。
- **批量操作**：`Ctrl` 多选、`Shift` 连续选择；批量删除、移动；右键复制到其他分组。
- **右键菜单**：空白区添加应用/URL/脚本/内置项目/UWP/分组；卡片可编辑、管理员运行、打开位置、打开方式、移动、复制、删除。
- **路径校验**：检测失效路径并集中到“无效”视图，可单独清理或回到原分组处理。
- **外观设置**：深色/浅色主题、字体大小/颜色/字体族、卡片宽高/字号/图标尺寸、侧边栏宽度、卡片与控制层遮罩透明度。
- **自定义背景**：支持 `png/jpg/jpeg/webp/bmp/gif/svg`，可调模糊、X/Y 缩放，按窗口大小异步渲染。
- **桌面集成**：系统托盘（显示/退出）、可配置全局快捷键切换窗口、窗口置顶、启动时隐藏、双击空白隐藏、开机自启、相对路径、单实例唤醒。
- **本地存储**：SQLite（沿用旧版表结构），设置保存在 `meta` 的 `ui_settings` JSON 中。

## 构建与运行

要求 Windows 10/11 x64、Rust stable（MSVC 工具链）。在 PowerShell 中：

```powershell
Set-Location 'D:\Code\codeSpace\my-quickstart\Quick-Launcher'
cargo build --release
.\target\release\quick-launcher.exe
```

- 发布配置：`opt-level=3`、`lto="fat"`、`codegen-units=1`、`panic="abort"`、`strip=true`。
- 当前 release 可执行文件约 **8.9 MB**。
- 首次编译需构建 `rusqlite`、`resvg`、`zune-jpeg`、`windows` 等依赖，release 构建约数分钟。

## 数据与旧版兼容

默认数据库路径与旧版 Tauri 一致，位于可执行文件旁的 `data\` 目录：

```text
<可执行文件所在目录>\data\launcher.db
```

例如 Scoop 安装的 `D:\Software\Scoop\apps\Quick-Launcher\current\Quick-Launcher.exe` 使用
`D:\Software\Scoop\apps\Quick-Launcher\current\data\launcher.db`。图标磁盘缓存位于同一数据目录下的
`icon-cache/`。可用环境变量覆盖：

| 环境变量 | 作用 |
| --- | --- |
| `QUICK_LAUNCHER_DB` | 指定完整数据库文件路径，优先级最高 |
| `QUICK_LAUNCHER_DATA_DIR` | 指定数据与图标缓存目录，数据库为 `<该目录>\launcher.db` |

CPUI 版沿用旧版的 SQLite 表结构与设置 JSON。把新版 exe 放到旧版安装目录（或替换旧版 exe）后，默认即读取同一份
`data\launcher.db`，无需复制或迁移。若从其他目录（例如 `Quick-Launcher\target\release\`）运行，新版默认使用**该 exe 同级**的
`data\` 目录，不会主动读取旧版安装目录的数据；可临时用环境变量指向旧数据目录：

```powershell
$env:QUICK_LAUNCHER_DATA_DIR = 'D:\Software\Scoop\apps\Quick-Launcher\current\data'
.\target\release\quick-launcher.exe
```

更早的版本可能把唯一一份数据库放在 `%LOCALAPPDATA%\my-quickstart\launcher.db`；如旧安装目录旁没有库，可先退出程序，再把该文件复制到
`<exe>\data\launcher.db`。若旧版仍在后台运行，请先退出旧版，避免两个应用同时修改同一份数据库。新版单实例只约束 CPUI 版自身，不会阻止旧版启动。

内置 UWP 列表与旧版一致，通过 `Get-StartApps` 获取开始菜单应用，因此也包含开始菜单里的 Win32 应用；列表在后台线程加载并在本次运行内缓存。

## 性能设计

- **无 WebView**：全部 UI 在 CPUI 即时模式界面中直接绘制，单个原生进程。
- **图标异步提取**：只为当前实际绘制的图标安排任务；单个串行 worker 避免 Explorer 并发取图标时偶发返回白色占位图。
- **图标缓存**：磁盘保存原始 RGBA，内存命中后直接生成位图；内存缓存按最近使用淘汰（约 12 MB / 512 项上限），不阻塞 UI 线程。
- **背景异步渲染**：120 ms 去抖、后台线程、丢弃过期修订；大 JPEG 使用 `zune-jpeg` 缩放 IDCT 按目标像素尺寸解码（不会先解出整张 10K 图片），SVG 用 `resvg`，模糊在降采样后的图层上进行。
- **刷新控制**：空闲不运行动画计时器；状态保存 350 ms 延迟；搜索/视图缓存只在查询、活动分组、失效集合或数据修订变化时重建；背景与主题也只在变化时重绘/重建。
- **其他**：SQLite WAL + `synchronous=NORMAL`，release 全量 LTO 与 strip。

### 实测参考

2026-12-25 同一台机器上，旧版（Tauri + WebView2，v0.1.10）与新版 release（v0.2.0）同时运行、稳定空载时的一次快照：

| 指标 | 旧 Tauri + WebView2（运行中测得） | 新 CPUI release |
| --- | --- | --- |
| 进程数 | 1 个主进程 + 6 个 `msedgewebview2` | 1 个主进程（另有 1 个 `conhost.exe`，由控制台子系统附带） |
| 工作集合计 | 约 1083 MB | 约 53 MB（主进程约 41 MB） |
| 私有工作集合计 | 约 198 MB | 约 12.2 MB（主进程 11.2 MB） |
| 私有提交内存合计 | 约 329 MB | 约 16.2 MB（主进程 14.8 MB） |
| 空载 CPU（15 秒窗口） | 0 ms | 0 ms |
| 可执行文件 | 12.07 MiB | 8.91 MiB |

以上是单次稳态观测，不是严格统计学基准。旧版多进程的工作集与私有提交主要来自 WebView2/Chromium 的浏览器、GPU、渲染器和实用工具进程；多进程工作集相加包含共享页面，私有工作集只统计各进程独占的物理内存。实测时旧版保持运行、未被停止或修改。此前记录的启动到取得主窗口句柄约 **221 ms**（首次冷启动，含数据库打开；背景/图标继续异步加载）。

2026-12-24 又以旧版当时的完整数据库副本（**原样设置**，`hideOnStartup=true`、`autoStart=true`、8 个分组、151 个条目）回归：首次启动保持隐藏，工作集约 23.3 MB、私有内存约 8.3 MB；第二次启动约 142–178 ms 转发后退出并唤醒首实例，自定背景、真实应用图标和全部 8 个分组均正常显示。导入默认数据目录后热缓存重启，窗口显示并稳定后工作集约 **32.0 MB**、私有内存约 **10.7 MB**，连续两个 2 秒空闲采样窗口的 CPU 增量均为 **0 ms**。配置的 `Ctrl+Alt+Space` 全局快捷键也已验证可隐藏并再次显示窗口。

## 测试与验证

```powershell
Set-Location 'D:\Code\codeSpace\my-quickstart\Quick-Launcher'
cargo test
```

常规测试验证视图缓存的跨组搜索与失效视图重建。另有需要夹具的可选视觉冒烟测试：

```powershell
$env:QL_TEST_DB = 'C:\path\to\launcher.db'        # 旧版数据库副本
$env:QL_SNAPSHOT_DIR = "$env:TEMP\ql-snapshots"
cargo test snapshot_probe -- --ignored --nocapture
```

该测试会把夹具数据库复制到临时目录，不修改源库；会依次切换并截图每个分组，再覆盖设置四个页签、右键菜单/编辑器、新建 URL、搜索、选择、拖拽排序、失效视图与 UWP 选择器等。条目填满首屏时，空白区交互改用条目最少的分组完成。上述流程已用旧版完整数据的副本实际跑通，截图存入 `QL_SNAPSHOT_DIR`。

release 版还以真实窗口脚本验证：启动显示自定背景和图标、第二次启动转发后退出且首实例存活、全局快捷键隐藏/显示、退出测试实例后无残留进程。

旧版的 `app_icons` 与 `icon-cache/*.png` 保留在数据库/目录中供旧版继续使用；新版不解析这些 PNG，而是按条目路径重新通过 Windows shell 提取图标并写入自己的 `.rgba` 缓存。实测默认分组的 42 个图标以及各分组截图均正常。

## 目录结构

```text
Quick-Launcher/
├─ Cargo.toml / Cargo.lock
├─ assets/icon.png                 # 窗口与托盘图标
├─ src/
│  ├─ main.rs                      # 单实例与 CPUI 应用入口
│  ├─ app.rs + app/               # 状态、动作、托盘/热键、窗口、背景调度、持久化
│  ├─ ui_home.rs + ui_home/       # 顶栏、侧边栏、卡片网格、选择栏
│  ├─ ui_dialogs.rs + ui_dialogs/ # 编辑器、新建 URL/脚本、内置/UWP 选择器、设置
│  ├─ platform.rs + platform/     # 启动、脚本、内置命令、UWP、自启、路径
│  ├─ model.rs / storage.rs       # 数据模型与 SQLite
│  ├─ icon.rs / icons.rs          # Windows 图标提取、磁盘与内存缓存
│  ├─ background.rs               # 背景图/渐变生成、缩放、模糊
│  ├─ theme.rs / builtins.rs / i18n.rs
│  └─ unit_tests.rs
└─ target/                        # 构建产物（已忽略）
```

## 已知事项

- **字体族**：字体族的选择会保存，但切换字体族后需重新启动应用才能完全生效；这受 CPUI 0.4.3 启动时加载字体的接口限制。
- 平台目标为 Windows；UWP、Shell 图标/打开方式和开机自启依赖 Windows API。
- 拖拽与复杂输入交互的端到端验证使用 `cpui-test` Harness；Windows 原生 `PostMessage` 注入无法可靠驱动该 UI 的输入。
