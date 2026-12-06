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

**主工具链：MSVC**（`stable-x86_64-pc-windows-msvc`）

- Visual Studio 2022 Build Tools 或 Community（提供 `cl.exe` / `link.exe`）
- Windows 10/11 SDK（提供 `rc.exe` 与 `kernel32.lib` 等导入库）

**备用工具链：GNU**（`stable-x86_64-pc-windows-gnu`）

- MinGW w64devkit（提供 gcc / ld / windres）
- 无 VS / Windows SDK 时使用

```powershell
# 切换主备
rustup default stable-x86_64-pc-windows-msvc   # MSVC 为主
rustup default stable-x86_64-pc-windows-gnu    # GNU 为主
```

两个工具链都能产出**零依赖单文件 exe**，差异：

| | MSVC（主） | GNU（备） |
|---|---|---|
| exe 体积 | ~1.3 MB | ~5.2 MB |
| 资源编译 | `rc.exe` | `windres` |
| CRT | 静态链接（`+crt-static`） | MinGW CRT |
| 额外依赖 | 无 | 无 |
| 中文路径 | 支持 | 不支持（MinGW ld 限制） |
### 步骤

```powershell
$env:CARGO_HOME = "<rustenv>\cargo"
$env:RUSTUP_HOME = "<rustenv>\rustup"
$env:Path = "$env:CARGO_HOME\bin;$env:Path"

# MSVC 主路径（.cargo/config.toml 已带 +crt-static）
cargo build --release --target x86_64-pc-windows-msvc

# GNU 备用路径
$env:Path = "C:\MinGW\w64devkit\bin;$env:Path"
$env:LIBRARY_PATH = "<rustenv>\lib"
cargo build --release --target x86_64-pc-windows-gnu
```

> **ASCII 路径**：GNU 工具链的 MinGW ld 无法处理中文路径，GNU 构建需把源码
> 复制到纯 ASCII 目录。MSVC 无此限制。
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


---

## v3 迭代日志（2026-12-07）

### 触发
用户把 exe 拷到新电脑，报 0xC0000135（找不到 WebView2Loader.dll）。要求把加载器编译进 exe。

### 根因链
`webview2-com-sys` 按 `target_env` **硬编码**选择加载器：
```rust
#[cfg_attr(target_env = "msvc", link(name = "WebView2LoaderStatic", kind = "static"))]
#[cfg_attr(not(target_env = "msvc"), link(name = "WebView2Loader.dll"))]
```
本机被 GNU 工具链限制（无 Windows SDK 库文件），所以永远走动态 DLL 分支。

### 解法（三步）
1. `vendor/webview2-com-sys`：内嵌打过补丁的 crate，无条件静态链接；`Cargo.toml` 用 `[patch.crates-io]` 指向它。
2. GNU 版 rustc 只按 `lib<name>.a` 解析静态库，故补丁后的 build.rs 额外把 `WebView2LoaderStatic.lib` 复制一份为 `libWebView2LoaderStatic.a`。
3. `src/msvc_crt.rs` 补齐 MSVC 符号（MinGW 未导出）。

### v3 新增的坑

#### 坑 14：GNU rustc 只认 lib<name>.a
- 现象：`could not find native static library 'WebView2LoaderStatic', perhaps an -L flag is missing?`
- 根因：`-L native` 已正确传入且文件就在该目录，但 GNU 版 rustc 解析静态库时只搜 `lib<name>.a`，不搜 `<name>.lib`。
- 解决：build.rs 里把 `.lib` 再复制一份为 `libWebView2LoaderStatic.a`。

#### 坑 15：MSVC 静态库引用 MinGW 没有的符号
- 现象：`undefined reference to '__security_cookie'` / `'_Init_thread_header'` / `'?nothrow@std@@3Unothrow_t@1@B'`。
- 根因：静态库由 MSVC 编译，引用 /GS 栈 cookie、线程安全静态初始化助手、MSVC STL 的 nothrow 与 placement new/delete。MinGW 的 CRT 和 libstdc++ 都不导出这些。
- 解决：`src/msvc_crt.rs` 用 `#[no_mangle]` / `#[export_name]` 提供最小实现。placement new/delete 用泄漏的 `Vec` 实现，delete 时 `Vec::from_raw_parts` 重建再 drop。

#### 坑 16：Rust 版本 API 差异
- `Vec::into_raw_parts()` 返回三元组 `(*mut u8, usize, usize)`（不是二元组，也不是 NonNull）。
- 不能显式调 `.drop()`（E0040），要用 `std::mem::drop(x)`。

#### 坑 17：git commit -m 多行消息被 PowerShell 吃掉
- 现象：消息里的 `"` 被 PowerShell 解释，git 报参数错误并打印 usage。
- 解决：消息写入文件，用 `git commit -F <file>`。

### v3 验证
- objdump：exe 的 DLL 导入表只剩系统 DLL，**无 WebView2Loader**。
- 纯净目录测试：目录里只放 exe（无任何 DLL），GUI 启动 15s 存活；`--auto` 无头清理 8 类、释放 360 MB。
- selftest：total=true（3 项全过）。
- 发布：GitHub Release v0.1.0，asset 与本地 exe SHA256 一致。

### 发布
- 仓库：https://github.com/leotse28/cache-cleaner
- Release：https://github.com/leotse28/cache-cleaner/releases/tag/v0.1.0
- asset：cache-cleaner-v0.1.0-x86_64.exe（5.22 MB，sha256 6d5bf63b...）


---

## v4 迭代日志（2026-12-07）

### 触发
用户要求把 Rust 工具链从 GNU 主/MSVC 备，切换为 **MSVC 主 / GNU 备**。

### 背景
此前 MSVC 不可用（无 Windows SDK 库文件）。现在本机已装 VS 2022 Community
（MSVC 14.36.32532）+ Windows SDK 10.0.19041.0（453 个 x64 导入库），
`rustc +stable-x86_64-pc-windows-msvc` 可正常编译链接。

### 改动
1. `build.rs` 工具链感知：GNU 用 `windres`，MSVC 用 `rc.exe`（自动定位
   Windows Kits 下最新版本），icon 嵌入两种工具链都生效。
2. `.cargo/config.toml` 纳入版本库，仅含**可移植**的 MSVC 段
   （`+crt-static`）；机器相关的 GNU 链接器路径从 config 移除，
   GNU 构建只需 MinGW 在 PATH。
3. `src/msvc_crt.rs` 用 `#[cfg(not(target_env = "msvc"))]` 门控：
   MSVC 提供这些符号，stub 会与之冲突（LNK2005）。
4. `rustup default stable-x86_64-pc-windows-msvc` 设为默认。

### 结果对比
| | MSVC（主） | GNU（备） |
|---|---|---|
| exe 体积 | **1.33 MB** | 5.22 MB |
| WebView2Loader 依赖 | 无 | 无 |
| VCRUNTIME140 依赖 | **无**（+crt-static） | 无 |
| 资源编译 | rc.exe | windres |

### 验证（MSVC 产物）
- objdump：仅系统 DLL，无 WebView2Loader / VCRUNTIME。
- 纯净目录（仅 exe）：GUI 启动 12s 存活；`--auto` 无头清理 8 类、释放 212 MB。
- selftest：total=true（3 项全过）。
- GNU 备用链路：仍可构建（5.22 MB，无 WebView2Loader 依赖）。

### 发布
- Release v0.1.0 asset 已替换为 MSVC 构建（1.33 MB，
  sha256 2f9b1b99...），与本地 exe 一致。
