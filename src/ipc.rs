use serde_json::{json, Value};
use wry::http::Request;

pub fn handle(req: Request<String>) -> String {
    let body = req.body().clone();
    let parsed: Value = serde_json::from_str(&body).unwrap_or_else(|_| json!({}));
    let action = parsed["action"].as_str().unwrap_or("").to_string();
    let categories: Vec<String> = parsed["categories"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default();

    let config = crate::store::load_config();

    let response = match action.as_str() {
        "scan" => {
            let res = crate::engine::scan(&categories, &config.whitelist);
            json!({
                "ok": true,
                "items": res.items,
                "totalBytes": res.total_bytes,
                "catSizes": res.cat_sizes
            })
        }
        "clean" => {
            let result = crate::engine::clean(&categories, &config.whitelist);
            let status = if result.errors.is_empty() { "ok" } else { "partial" };
            let now = now_str();
            let entry = crate::store::HistoryEntry {
                time: now,
                categories: categories.clone(),
                freed_bytes: result.freed_bytes,
                status: status.into(),
                errors: result.errors.clone(),
            };
            let history = crate::store::append_history(entry);
            json!({
                "ok": true,
                "removed": result.removed,
                "freedBytes": result.freed_bytes,
                "errors": result.errors,
                "history": history
            })
        }
        "getconfig" => {
            json!({ "ok": true, "whitelist": config.whitelist, "schedule": config.schedule })
        }
        "setconfig" => {
            if let Some(sched) = parsed["schedule"].as_object() {
                let mut c = config.clone();
                if let Some(enabled) = sched.get("enabled").and_then(|v| v.as_bool()) {
                    c.schedule.enabled = enabled;
                }
                if let Some(freq) = sched.get("freq").and_then(|v| v.as_str()) {
                    c.schedule.freq = freq.to_string();
                }
                if let Some(time) = sched.get("time").and_then(|v| v.as_str()) {
                    c.schedule.time = time.to_string();
                }
                crate::store::save_config(&c);
                json!({ "ok": true, "schedule": c.schedule })
            } else {
                json!({ "ok": true })
            }
        }
        "gethistory" => {
            let h = crate::store::load_history();
            json!({ "ok": true, "entries": h })
        }
        "addwhitelist" => {
            let path = parsed["path"].as_str().unwrap_or("").trim().to_string();
            if path.is_empty() {
                json!({ "ok": false, "error": "路径为空" })
            } else {
                let mut c = config.clone();
                if !c.whitelist.iter().any(|w| w.eq_ignore_ascii_case(&path)) {
                    c.whitelist.push(path);
                    crate::store::save_config(&c);
                }
                json!({ "ok": true, "whitelist": c.whitelist })
            }
        }
        "removewhitelist" => {
            let path = parsed["path"].as_str().unwrap_or("").to_string();
            let mut c = config.clone();
            c.whitelist.retain(|w| w != &path);
            crate::store::save_config(&c);
            json!({ "ok": true, "whitelist": c.whitelist })
        }
        "schedule" => {
            let freq = parsed["freq"].as_str().unwrap_or("weekly").to_string();
            let time = parsed["time"].as_str().unwrap_or("03:00").to_string();
            let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
            match crate::scheduler::register(&exe, &freq, &time) {
                Ok(()) => {
                    let mut c = config.clone();
                    c.schedule.enabled = true;
                    c.schedule.freq = freq;
                    c.schedule.time = time;
                    crate::store::save_config(&c);
                    json!({ "ok": true, "schedule": c.schedule })
                }
                Err(e) => json!({ "ok": false, "error": e }),
            }
        }
        "unschedule" => {
            match crate::scheduler::unregister() {
                Ok(()) => {
                    let mut c = config.clone();
                    c.schedule.enabled = false;
                    crate::store::save_config(&c);
                    json!({ "ok": true, "schedule": c.schedule })
                }
                Err(e) => json!({ "ok": false, "error": e }),
            }
        }
        "diskinfo" => {
            let mut drives = Vec::new();
            for d in crate::engine::list_drives() {
                let root = format!("{}:\\\\", d);
                let (total, free) = disk_info_for(&root);
                drives.push(json!({ "drive": d.to_string(), "total": total, "free": free }));
            }
            json!({ "ok": true, "drives": drives })
        }
        "selftest" => {
            let result = parsed["result"].clone();
            let _ = std::fs::write(
                "selftest-result.json",
                serde_json::to_string_pretty(&result).unwrap_or_default(),
            );
            json!({ "ok": true })
        }
        _ => json!({ "ok": false, "error": "unknown action" }),
    };

    response.to_string()
}

fn now_str() -> String {
    let now = std::time::SystemTime::now();
    let secs = now.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    // 简化时间戳（本地时间近似，用 UTC+8 偏移）
    let t = secs + 8 * 3600;
    let days = t / 86400;
    let rem = t % 86400;
    let h = rem / 3600;
    let m = (rem % 3600) / 60;
    let s = rem % 60;
    let (y, mo, d) = civil_from_days(days as i64);
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, mo, d, h, m, s)
}

// 天数 → 公历（Howard Hinnant 算法）
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn disk_info_for(root: &str) -> (u64, u64) {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let root: Vec<u16> = std::ffi::OsStr::new(root).encode_wide().chain([0]).collect();
        unsafe {
            let mut free = 0u64;
            let mut total = 0u64;
            let mut total_free = 0u64;
            let ok = windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
                windows::core::PCWSTR(root.as_ptr()),
                Some(&mut free),
                Some(&mut total),
                Some(&mut total_free),
            );
            if ok.is_ok() {
                return (total, free);
            }
        }
    }
    (0, 0)
}
