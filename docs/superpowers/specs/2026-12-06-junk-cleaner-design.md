# 设计文档：清理电脑垃圾工具（junk-cleaner）

> 日期：2026-12-06
> 方案：A — Rust 引擎 + WebView2 前端（tao + wry）
> 依据：rust-desktop-app skill（MD Reader 已验证流程）

## 1. 背景与目标

用户电脑空间持续减少，需要一个 Windows 桌面工具清理常见垃圾。目标：可预览、可确认、安全的清理工具，交付源码 + 构建说明 + exe。

## 2. 需求（已与用户确认）

| # | 需求 | 说明 |
|---|---|---|
| R1 | 清理 7 类垃圾 | 临时文件、Windows 更新缓存、浏览器缓存、回收站、缩略图/图标缓存、崩溃转储/日志、包管理器缓存 |
| R2 | GUI 形态 | 带简单窗口界面（勾选类别、扫描、预览、确认、结果） |
| R3 | dry-run 预览 | 默认只扫描列出可清理项（路径+大小），不删除 |
| R4 | 二次确认 | 用户确认后才执行删除 |
| R5 | 交付 | 源码 + README 构建/使用说明 + 编译 exe |

## 3. 架构

- **宿主**：tao（窗口）+ wry（WebView2 渲染）
- **Rust 侧**：清理引擎（engine.rs）+ IPC 桥（ipc.rs）
- **前端**：HTML/JS（ui/），调用 IPC 完成扫描/清理
- **IPC**：wry 的 IPC handler（前端 `window.ipc.postMessage` → Rust 回调 → 返回结果）

## 4. 模块划分

| 文件 | 职责 |
|---|---|
| src/main.rs | tao 事件循环、窗口创建、wry WebView 初始化、IPC 注册 |
| src/engine.rs | 清理引擎：扫描/预览/删除 7 类垃圾；大小统计 |
| src/ipc.rs | IPC 协议：scan / clean 请求与响应 |
| ui/index.html | GUI 布局（类别勾选、扫描按钮、预览列表、确认、结果） |
| ui/app.js | 前端逻辑（调用 IPC、渲染列表、确认流程） |
| ui/style.css | 样式 |

## 5. 清理逻辑（7 类）

| 类别 | 目标路径 | 说明 |
|---|---|---|
| 临时文件 | `%TEMP%`、`C:\Windows\Temp` | 用户临时目录 + 系统临时（需管理员） |
| Windows 更新缓存 | `C:\Windows\SoftwareDistribution\Download` | 更新下载缓存（需管理员） |
| 浏览器缓存 | Chrome/Edge/Firefox 缓存目录 | `%LOCALAPPDATA%\Google\Chrome\User Data\*` 等 |
| 回收站 | 清空回收站 | SHEmptyRecycleBin 或删除 $Recycle.Bin 内容 |
| 缩略图/图标缓存 | Explorer 缩略图缓存 | `%LOCALAPPDATA%\Microsoft\Windows\Explorer` 缩略图 |
| 崩溃转储/日志 | minidump、旧 .log | `%LOCALAPPDATA%\CrashDumps`、旧日志 |
| 包管理器缓存 | cargo / npm / pip 缓存 | `%USERPROFILE%\.cargo\registry`、npm-cache、pip cache |

## 6. 安全机制（对齐 security.md S8）

- 默认 dry-run：只扫描列出，绝不删除
- 二次确认：清理前用户明确确认
- 删除前记录当前状态与反向信息
- 跳过系统关键文件与白名单（如 `C:\Windows\System32` 内不递归删）
- `C:\Windows` 下路径若需管理员权限：提示用户，不静默提权
- 回收站清空为不可逆操作，单独高亮警示

## 7. IPC 协议

```text
前端 → Rust:  { action: "scan", categories: [...] }
Rust → 前端:  { items: [{path, size, category}], totalBytes }
前端 → Rust:  { action: "clean", categories: [...] }
Rust → 前端:  { removed: [{path, bytes}], freedBytes, errors: [...] }
```

## 8. 验证方法（三层，全部通过才算完成）

1. `node --check` 每个 JS 资产（语法门禁）
2. 应用 selftest（两阶段：DOMContentLoaded 渲染 / 完整 UI 流程，结果写 selftest-result.json）
3. `cargo test` + CDP 可视化截图（人眼确认交互路径）

## 9. 风险与已知陷阱

- WebView2 依赖系统运行时（Windows 10/11 自带）
- `prefers-reduced-motion` 用 `transition-duration: 0s`（skill 陷阱 1）
- 模块顶层导出引用后声明的 const → TDZ（skill 陷阱 2）
- 自检同批次重 DOM 操作后样式不触发重排（skill 陷阱 3）
- 控制台 GBK 乱码是显示问题，文件内容 UTF-8 正常，勿"修复"

## 10. 未决项

- 回收站清空（不可逆）默认是否纳入"一键清理"？——默认纳入但单独勾选 + 高亮警示
- 管理员权限处理：检测到需要提权的路径时，提示用户以管理员运行，程序不自我提权
