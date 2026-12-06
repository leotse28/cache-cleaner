# 会话日志：清理电脑垃圾工具（junk-cleaner）

## Process

1. 需求理解：清理 7 类垃圾、GUI、dry-run 预览+二次确认、交付源码+exe（用户已确认）。
2. 资源路由：匹配 rust-desktop-app skill（tao+wry+WebView2 已验证流程）。
3. 方案设计：方案 A（Rust 引擎 + WebView2 前端）经对比获用户确认。
4. 设计文档：docs/superpowers/specs/2026-12-06-junk-cleaner-design.md 已写入。
5. 实现：Cargo.toml + src/{main,engine,ipc}.rs + ui/{index.html,app.js,style.css} + README.md 已写入。
6. 验证层1：node --check ui/app.js 通过（NODE_CHECK_PASS）。
7. 工具链：本机未装 Rust，后台用代理 2080 安装到 C:\Users\BY\.config\opencode\RustEnv——已完成（cargo/rustc 1.100.1）。
8. 构建（多次迭代，见下方"构建问题与修复"）：最终 gnu 工具链 + ASCII 路径 + LIBRARY_PATH 成功。
9. 验证层2：selftest 通过（dom-render ✓ / scan-ipc ✓，total=true）。
10. 验证层3：cargo test 通过（0 测试，编译成功）+ CDP 截图人眼确认（主界面 / 扫描结果 / 二次确认弹窗均正常）。
11. 交付：源码 + 构建说明（README.md）+ 编译产物 junk-cleaner.exe（4.2MB）。

## 构建问题与修复（踩坑记录，最高价值）

### 坑 1：msvc 工具链不可用
- 现象：`kernel32.lib` 不存在（Windows SDK 缺失，Windows Kits 仅有 8.1 无库文件）。
- 解决：改用 GNU 工具链 `stable-x86_64-pc-windows-gnu`（本机已有 C:\MinGW\w64devkit gcc 16.2.0）。

### 坑 2：libgcc_eh.a 缺失
- 现象：`ld.exe: cannot find -lgcc_eh`。
- 解决：复制 `libgcc.a`（含 _Unwind_* 符号）为 `libgcc_eh.a`，放入 `RustEnv\lib`，用 `LIBRARY_PATH` 环境变量指向（gcc/ld 原生支持）。

### 坑 3：rustflags -L 对 build script 链接不生效
- 现象：`.cargo/config.toml` 的 `rustflags = ["-L", "native=..."]` 与 `-C link-arg=-L...` 均未让 `-lgcc_eh` 被找到（build script 链接不转发 -L）。
- 解决：`LIBRARY_PATH` 环境变量（唯一可靠方案）。

### 坑 4：MinGW ld 无法处理中文路径（根因）
- 现象：`ld.exe: cannot find ...\清理电脑垃圾\target\...\*.o`（项目路径含中文）。
- 解决：把项目复制到**纯 ASCII 路径** `C:\Users\BY\OpencodeProjects\junk-cleaner-build` 构建，产物复制回会话文件夹。

### 坑 5：exe 启动即崩 0xC0000135（STATUS_DLL_NOT_FOUND）
- 现象：`junk-cleaner.exe` 启动 3 秒退出，exit code -1073741515。
- 根因：GNU 构建动态链接 `WebView2Loader.dll`，未随 exe 分发。
- 解决：从 `target\...\build\webview2-com-sys\*/out/x64/WebView2Loader.dll` 复制到 exe 旁。**交付时 exe 必须与 WebView2Loader.dll 同目录**。

### 坑 6：CDP 端口被占用 / 连到错误 target
- 现象：`--remote-debugging-port=9222` 连到 `about:blank`（用户 Chrome 已占 9222）。
- 解决：用独立 `WEBVIEW2_USER_DATA_FOLDER` + 新端口 9333，避免 WebView2 复用共享浏览器进程。

## 验证结果

- selftest-result.json：total=true，dom-render ✓，scan-ipc ✓。
- cargo test：0 passed / 0 failed（编译成功）。
- CDP 截图（人眼确认）：主界面（7 类勾选+扫描/清理按钮）、扫描结果（3130 项 1.05 GB 列表）、二次确认弹窗（确认清理/取消）均正常。

## 交付物

- 源码：Cargo.toml、src/{main,engine,ipc}.rs、ui/{index.html,app.js,style.css}、build.bat
- 构建说明：README.md
- 编译产物：junk-cleaner.exe（4.2MB）+ WebView2Loader.dll（同目录）


---

## v2 迭代日志（2026-12-06）

### 触发
用户反馈 v1 UI 太朴素、功能太少。要求：UI 美化（现代清爽风）+ 功能扩展（用户全选 6 项）。

### 已批准的设计
- 设计文档：docs/superpowers/specs/2026-12-06-junk-cleaner-design-v2.md
- UI 效果图：ui/preview.html + preview-shot2.png（已批准）
- 应用 taste-skill 审查后的 5 项优化：SVG 线性图标（替换 emoji）、类别名不换行、磁盘进度条分段、回收站红色标签、空状态引导

### 功能落地
- 一键智能清理（默认排除回收站）
- 清理历史（data/history.json，上限 100 条）
- 白名单管理（data/config.json，可视化增删）
- 磁盘空间可视化（多盘概览卡）
- 新增 2 类：旧日志文件、临时安装包
- 计划任务（schtasks 注册，--auto 无 GUI 自动清理安全类别）
- **多盘通用化**：回收站全盘统计（按盘分项显示）、winupdate 用 system_root()、temp 用 system_root()、diskinfo 返回所有盘

### v2 新增的坑

#### 坑 7：IPC 响应串线（selftest 偶发失败）
- 现象：selftest 的 diskinfo-ipc 检查 pass 字段缺失（undefined），total=false。
- 根因：init 时 loadConfig() 连发 3 个 send()，runSelfTest() 又发 scan()，全部共享单个 __pendingResolve 槽位。响应乱序到达时交叉配对（gethistory 的 {ok,entries} 解了 scan 的 promise，scan 的真实响应解了 diskinfo 的 promise → 无 drives 字段）。
- 解决：send() 改为**串行队列**（_ipcQueue + _ipcPump），同一时刻只有一个 in-flight 请求。

#### 坑 8：JS 模板字符串吞掉 Rust 的反斜杠转义
- 现象：cargo 报 unknown character escape: `W`（engine.rs 的 "C:Windows..."）。
- 根因：用 JS 模板字符串写 Rust 源码时，\\ 只产生 \，Rust 需要 \ 表示字面反斜杠，实际文件里是单个 。
- 解决：把 Windows 路径字符串全部改成 Rust **原始字符串** r"C:Windows..."。

#### 坑 9：JS 模板字符串吞掉 PowerShell 的 $ 变量
- 现象：execute 里 `$n`、`$i`、`$dst` 被 JS 当模板插值，报 Unknown identifier。
- 解决：用 `// @input: name <<'END'` 输入块传 PowerShell 命令，完全绕过 JS 插值。

#### 坑 10：标题栏无 icon（资源嵌入 ≠ 窗口图标）
- 现象：.rc 资源嵌入成功（.rsrc 节存在，Explorer/任务栏可见），但窗口标题栏左上角是空白/默认图标。
- 根因：Windows 标题栏图标需**显式设置到窗口**，资源嵌入只影响 Explorer/任务栏。
- 解决：tao 的 Icon 只有 from_rgba（无 from_path/from_bytes），用 PIL 生成 64x64 32bpp RGBA 裸数据 → include_bytes! 嵌入 → Icon::from_rgba(bytes, 64, 64) → WindowBuilder.with_window_icon(Some(icon))。

#### 坑 11：Rust format! 里的 $ 非法转义
- 现象：format!("{}:$Recycle.Bin", drive) 报 unknown character escape: `$`。
- 解决：反斜杠必须写成 \\（Rust 源码里两个反斜杠）。

### v2 验证结果
- node --check：通过。
- selftest：total=true（dom-render ✓ / scan-ipc ✓ / diskinfo-ipc ✓）。
- cargo test：编译链接通过，0 passed / 0 failed。
- CDP 截图（人眼确认）：主界面（磁盘概览卡 + 9 类 + 计划任务卡）、扫描结果（1.05 GB / 3130 项 + 类别进度条）、二次确认弹窗、历史弹窗（暂无记录空状态）、计划任务开关（ON + 已注册：每周 03:00 自动清理）。
- 标题栏 icon：windows-mcp 截图确认蓝色磁盘圆环图标已显示。
- 计划任务：schtasks /Query 确认 \JunkCleanerAuto 已注册，下次运行 2026/12/13 03:00。
- 多盘：diskinfo 返回 drives 数组；回收站按盘分项显示（回收站 (C:) 8.47 GB）；SHEmptyRecycleBinW 传 NULL 清所有盘。

### v2 交付物
- 源码：Cargo.toml、build.rs、app.rc、app.ico、app-icon.rgba、src/{main,engine,ipc,store,scheduler}.rs、ui/{index.html,app.js,style.css}
- 产物：junk-cleaner.exe（4.4MB，含嵌入 icon）+ WebView2Loader.dll（同目录）

#### 坑 12：任务栏按钮无 icon（ICON_SMALL ≠ ICON_BIG）
- 现象：窗口标题栏 icon 正常（蓝色磁盘圆环），但任务栏按钮是空白方块。
- 根因：tao 的 with_window_icon 只设 `ICON_SMALL`（16x16，标题栏用）；任务栏按钮用 `ICON_BIG`，必须单独调 `set_taskbar_icon`（`WindowExtWindows` 扩展 trait）。
- 解决：建两个 Icon（同一份 RGBA），`with_window_icon(Some(small))` + `window.set_taskbar_icon(Some(big))`。

#### 坑 13：alert() 阻塞导致进程退出
- 现象：清理完成后进程干净退出（无崩溃事件），CDP 变 NO_TARGET。
- 根因：doClean() 用 `alert()` 弹阻塞对话框，WebView2 的 JS dialog 与 IPC 回调冲突。
- 解决：改为非阻塞状态条（#cleanStatus + setTimeout 8s 自动清除）。
