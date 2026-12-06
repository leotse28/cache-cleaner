# cache-cleaner

Windows 清理电脑垃圾工具。Rust 后端 + WebView2 前端，单文件便携 EXE。

![icon](app-icon-256.png)

## 功能

- **9 类垃圾扫描**：临时文件、Windows 更新缓存、浏览器缓存、回收站、缩略图/图标缓存、崩溃转储/日志、包管理器缓存、旧日志文件、临时安装包
- **dry-run 预览**：先扫描列出，绝不直接删除；清理前二次确认
- **一键智能清理**：自动勾选安全类别（默认排除回收站）
- **白名单管理**：可视化增删保护路径，内置保护 System32 / WinSxS / Program Files 等
- **磁盘空间可视化**：多盘概览卡，已用 / 可清理 / 剩余分段进度条
- **清理历史**：时间、类别、释放量、状态，持久化到 JSON
- **计划任务**：每日 / 每周定时自动清理安全类别（Windows 任务计划程序，不常驻）
- **多盘通用**：回收站按盘分项扫描，系统盘动态识别，环境变量跟随用户盘

## 安全机制

- 默认 dry-run：只扫描列出，绝不删除
- 二次确认：清理前明确确认弹窗
- 回收站清空不可逆，单独红色警示
- 白名单 + 内置 PROTECTED 路径过滤
- 一键智能清理默认排除回收站
- 计划任务 `--auto` 只清安全类别（不含回收站）

## 界面

![UI](docs/ui-preview.png)

## 构建

### 环境

- Rust 工具链 `stable-x86_64-pc-windows-gnu`（GNU，非 msvc——本机无 Windows SDK 库文件）
- MinGW w64devkit（提供 gcc / ld / windres）
- Python + Pillow（生成图标，可选）

### 步骤

```powershell
# 1. 环境变量
$env:CARGO_HOME = "<rustenv>\cargo"
$env:RUSTUP_HOME = "<rustenv>\rustup"
$env:Path = "$env:CARGO_HOME\bin;C:\MinGW\w64devkit\bin;$env:Path"
$env:LIBRARY_PATH = "<rustenv>\lib"

# 2. 构建（项目路径必须为纯 ASCII——MinGW ld 无法处理中文路径）
cargo build --release --target x86_64-pc-windows-gnu
```

### 交付

```
junk-cleaner.exe    # 单文件，无需任何依赖 DLL
data/               # 运行时生成：config.json + history.json
```

**WebView2 加载器已静态链接**，exe 可直接拷到任意 Windows 机器运行，
不需要随附 `WebView2Loader.dll`（目标机器仍需已安装 WebView2 Runtime，
Windows 10/11 通常随 Edge 自带）。

### 构建要点

- **GNU 工具链**：msvc 需 Windows SDK 库文件，本机缺失，故用 gnu
- **LIBRARY_PATH**：`rustflags -L` 对 build script 链接不生效，环境变量是唯一可靠方案
- **ASCII 路径**：MinGW ld 无法处理中文路径，需复制到纯 ASCII 目录构建
- **icon 嵌入**：`build.rs` 用 `windres` 编译 `app.rc` 嵌入 `app.ico`（Explorer/任务栏）；
  标题栏与任务栏按钮另需 `Icon::from_rgba` + `with_window_icon` + `set_taskbar_icon`

### 静态链接 WebView2 加载器

`webview2-com-sys` 按 `target_env` 硬编码选择加载器：msvc 用静态库，
其他工具链一律用动态 DLL。本项目被 GNU 工具链限制，因此：

1. `vendor/webview2-com-sys` 内嵌一份打过补丁的 crate，把
   `cfg_attr(target_env = "msvc", ...)` 换成无条件
   `#[link(name = "WebView2LoaderStatic", kind = "static")]`，
   并在 `Cargo.toml` 用 `[patch.crates-io]` 指向它。
2. GNU 版 rustc 只按 `lib<name>.a` 解析静态库，故补丁后的 build.rs 额外把
   `WebView2LoaderStatic.lib` 复制一份为 `libWebView2LoaderStatic.a`。
3. 该静态库由 MSVC 编译，引用了 MinGW 未导出的符号，由 `src/msvc_crt.rs` 补齐：
   /GS 栈 cookie、线程安全静态初始化助手、MSVC STL 的 `std::nothrow`
   与 placement new/delete。

## 使用

```
junk-cleaner.exe              # 正常 GUI
junk-cleaner.exe --auto       # 无 GUI 自动清理安全类别（计划任务用）
junk-cleaner.exe --selftest   # 自检
```

## 架构

```
src/
  main.rs       tao 事件循环、wry 初始化、窗口 icon、--auto/--selftest 分支
  engine.rs     扫描/清理 9 类、大小统计、白名单过滤、多盘支持
  ipc.rs        IPC 协议分发（scan/clean/config/history/whitelist/schedule/diskinfo）
  store.rs      config.json / history.json 持久化
  scheduler.rs  schtasks 注册/取消/查询
  msvc_crt.rs     MSVC CRT/STL 符号补齐（静态链接 WebView2 加载器所需）
vendor/
  webview2-com-sys  打过补丁的 crate：无条件静态链接加载器
ui/
  index.html    布局（磁盘概览 / 类别面板 / 操作区 / 历史 / 白名单 / 计划任务）
  style.css     设计令牌（品牌蓝 #2563EB、圆角 12px、柔和阴影）
  app.js        前端逻辑（串行 IPC 队列、渲染、selftest）
```

## 已知限制

- Windows 更新缓存清理需管理员权限，非管理员时该类会报"拒绝访问"
- 被占用文件（Excel/Word 诊断日志、运行中进程）无法删除，状态标记为"部分失败"
- 回收站清空不可逆

## License

MIT
