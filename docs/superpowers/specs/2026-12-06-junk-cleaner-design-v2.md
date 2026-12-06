# 设计文档 v2：清理电脑垃圾工具（junk-cleaner）— UI 改造 + 功能扩展

> 日期：2026-12-06（v2，在 v1 基础上扩展）
> 方案：A — Rust 引擎 + WebView2 前端（tao + wry）
> 依据：rust-desktop-app skill（已验证流程）+ frontend-design / brainstorming skill

## 1. 目标

用户反馈 v1 UI 太朴素、功能太少。本次目标：
1. **UI 改造**为现代清爽风（已批准的设计效果图）。
2. **功能扩展**：一键智能清理、清理历史记录、白名单管理、磁盘空间可视化、更多清理类别、计划任务（用户全选 6 项）。

## 2. 需求（已与用户确认）

| # | 需求 | 说明 |
|---|---|---|
| R1 | UI 现代清爽 | 磁盘概览卡、左侧类别面板（图标+大小+进度条）、右侧操作区+结果、底部历史表；大留白圆角柔和阴影品牌蓝 |
| R2 | 一键智能清理 | 单按钮自动勾选安全类别并执行（默认排除回收站，除非用户手动勾选） |
| R3 | 清理历史记录 | 每次清理记录时间/类别/释放/状态，持久化到 JSON，可查看 |
| R4 | 白名单管理 | UI 可视化增删白名单路径，持久化；内置保护路径不可删 |
| R5 | 磁盘空间可视化 | 顶部概览卡显示 C 盘已用/总量/可清理，进度条；类别面板每类占比条 |
| R6 | 更多清理类别 | 新增：旧日志文件（.log/.old/.bak）、临时安装包（*.tmp 安装残留）、DISM 组件清理提示 |
| R7 | 计划任务 | 定时自动清理（每日/每周），通过 Windows 任务计划程序注册，程序提供开关 |

## 3. 架构（v2 变更）

v1 架构不变（tao + wry + engine + ipc + ui），新增：

- **持久化层**：`config.json`（白名单、计划任务设置）+ `history.json`（清理历史），存于 exe 同目录 `data/`
- **Rust 新增模块**：`src/store.rs`（config/history 读写）、`src/scheduler.rs`（任务计划注册/取消）
- **IPC 扩展**：`scan`（含各类大小）、`clean`、`getconfig`、`setconfig`、`gethistory`、`addwhitelist`、`removewhitelist`、`schedule`、`unschedule`、`diskinfo`

## 4. 模块划分（v2）

| 文件 | 职责 | 变更 |
|---|---|---|
| src/main.rs | tao 事件循环、wry 初始化、IPC 注册 | 注册新 IPC 动作 |
| src/engine.rs | 扫描/清理 8+ 类；大小统计 | 新增类别、白名单过滤 |
| src/ipc.rs | IPC 协议分发 | 扩展全部动作 |
| src/store.rs | config/history JSON 持久化 | **新增** |
| src/scheduler.rs | Windows 任务计划注册/取消 | **新增** |
| ui/index.html | 新布局 | 重写 |
| ui/app.js | 前端逻辑 | 重写 |
| ui/style.css | 新样式 | 重写 |

## 5. 清理类别（v2，8+ 类）

| 类别 | 目标 | 新增? |
|---|---|---|
| 临时文件 | %TEMP%、C:\Windows\Temp | — |
| Windows 更新缓存 | SoftwareDistribution\Download | — |
| 浏览器缓存 | Chrome/Edge/Firefox | — |
| 回收站 | SHEmptyRecycleBin（不可逆，单独警示） | — |
| 缩略图/图标缓存 | Explorer 缩略图 | — |
| 崩溃转储/日志 | CrashDumps | — |
| 包管理器缓存 | cargo/npm/pip | — |
| 旧日志文件 | *.log/*.old/*.bak（用户目录，白名单外） | **新增** |
| 临时安装包 | *.tmp、*~、安装残留 | **新增** |

## 6. 功能规格

### R2 一键智能清理
- 前端：一键按钮 → 自动勾选安全类别（temp/winupdate/browser/thumb/crashlog/pkgcache/oldlog/tmpinstall，**不含 recycle**）→ 直接弹二次确认 → 执行。
- 若用户已手动勾选 recycle，则保留并警示。

### R3 清理历史
- 每次 clean 成功后：`{time, categories, freedBytes, status, errors}` 追加到 history.json（上限 100 条）。
- 前端历史表展示最近 5 条。

### R4 白名单
- `config.json` 存 `whitelist: [path,...]`。
- engine 扫描/清理时过滤白名单 + 内置 PROTECTED。
- 内置保护（System32 等）不可通过 UI 删除；用户白名单可增删。
- 前端类别面板底部：白名单输入框 + 列表 + 删除按钮。

### R5 磁盘可视化
- 前端 `getconfig`/扫描后调 `diskinfo` → C 盘已用/总量/剩余 + 进度条。
- 类别面板每类扫描后显示大小 + 占比条（相对最大类）。

### R6 更多类别
- 旧日志文件：扫描用户目录下 `*.log`、`*.old`、`*.bak`（跳过受保护/白名单）。
- 临时安装包：`%TEMP%` 下 `*.tmp`、`*~` 及安装残留目录。

### R7 计划任务
- 用 `schtasks` 注册：`/Create /TN "JunkCleanerAuto" /TR "<exe> --auto" /SC WEEKLY /ST 03:00`（或 DAILY）。
- 程序 `--auto` 参数：无 GUI 运行，自动清理安全类别，写 history，退出。
- 前端提供开关（启用/停用）+ 频率选择（每日/每周）。
- 不常驻（任务计划程序负责触发）。

## 7. 安全机制（不变 + 补充）

- 默认 dry-run：只扫描列出，绝不删除。
- 二次确认：清理前明确确认。
- 白名单 + 内置 PROTECTED 过滤。
- 回收站清空不可逆，单独高亮警示。
- 一键智能清理默认排除回收站。
- 计划任务 `--auto` 只清安全类别（不含回收站）。

## 8. IPC 协议（v2）

```text
scan       → { items:[{path,size,category}], totalBytes, catSizes:{cat:bytes} }
clean      → { removed, freedBytes, errors, historyEntry }
getconfig  → { whitelist:[], schedule:{enabled,freq,time} }
setconfig  → { ok }   (body: {schedule})
gethistory → { entries:[{time,categories,freedBytes,status}] }
addwhitelist  {path} → { ok, whitelist }
removewhitelist {path} → { ok, whitelist }
schedule   {freq,time} → { ok, error? }
unschedule → { ok }
diskinfo   → { total, free, used, percent }
```

## 9. 验证方法（三层，全部通过才算完成）

1. `node --check` 每个 JS 资产。
2. 应用 selftest（DOM 渲染 + scan IPC + 各功能 IPC 往返，结果写 selftest-result.json）。
3. `cargo test` + CDP 截图人眼确认（主界面、扫描、确认弹窗、历史、白名单、计划任务开关）。

## 10. 风险与已知陷阱

- 计划任务 `schtasks` 需权限；失败时前端提示（不静默）。
- `--auto` 无 GUI：wry 初始化需跳过（main.rs 检测参数分支）。
- 历史/config JSON 损坏时重建默认（不崩溃）。
- 保留 v1 全部陷阱（GBK 乱码、WebView2Loader.dll、ASCII 路径构建、CDP 端口）。
- emoji 图标部分系统不渲染（如 🔄）——改用 SVG 或兼容字符。
