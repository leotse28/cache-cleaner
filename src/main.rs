#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod ipc;
mod scheduler;
#[cfg(not(target_env = "msvc"))]
mod msvc_crt;
mod store;

use std::cell::RefCell;
use std::rc::Rc;

use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Icon, WindowBuilder},
};
use tao::platform::windows::WindowExtWindows;
use wry::{WebView, WebViewBuilder};

fn main() -> wry::Result<()> {
    // --auto：无 GUI 自动清理安全类别（计划任务触发）
    if std::env::args().any(|a| a == "--auto") {
        let cats: Vec<String> = engine::SAFE_CATEGORIES.iter().map(|s| s.to_string()).collect();
        let config = store::load_config();
        let result = engine::clean(&cats, &config.whitelist);
        let status = if result.errors.is_empty() { "ok" } else { "partial" };
        let entry = store::HistoryEntry {
            time: String::new(),
            categories: cats,
            freed_bytes: result.freed_bytes,
            status: status.into(),
            errors: result.errors.clone(),
        };
        store::append_history(entry);
        std::process::exit(0);
    }

    let event_loop = EventLoop::new();
    let icon_bytes: &[u8] = include_bytes!("../app-icon.rgba");
    let window_icon = Icon::from_rgba(icon_bytes.to_vec(), 64, 64)
        .expect("failed to load window icon");
    let taskbar_icon = Icon::from_rgba(icon_bytes.to_vec(), 64, 64)
        .expect("failed to load taskbar icon");
    let window = WindowBuilder::new()
        .with_title("清理电脑垃圾")
        .with_inner_size(tao::dpi::LogicalSize::new(1100.0, 860.0))
        .with_window_icon(Some(window_icon))
        .build(&event_loop)
        .expect("failed to build window");
    // 任务栏按钮用 ICON_BIG，需单独设置
    window.set_taskbar_icon(Some(taskbar_icon));

    let mut html = build_html();
    if std::env::args().any(|a| a == "--selftest") {
        html = html.replace("</head>", "<script>window.__SELFTEST__=true;</script></head>");
    }

    let webview_handle: Rc<RefCell<Option<WebView>>> = Rc::new(RefCell::new(None));
    let handler_handle = webview_handle.clone();

    let webview = WebViewBuilder::new()
        .with_html(html)
        .with_ipc_handler(move |req| {
            let response = ipc::handle(req);
            let js = format!("window.__ipcResponse({})", response);
            if let Some(wv) = handler_handle.borrow().as_ref() {
                let _ = wv.evaluate_script(&js);
            }
        })
        .build(&window)
        .expect("failed to build webview");

    *webview_handle.borrow_mut() = Some(webview);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}

fn build_html() -> String {
    let template = include_str!("../ui/index.html");
    let style = include_str!("../ui/style.css");
    let script = include_str!("../ui/app.js");
    template
        .replace("/*__STYLE__*/", style)
        .replace("/*__SCRIPT__*/", script)
}
