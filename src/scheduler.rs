use std::process::Command;

// 用 schtasks 注册/取消计划任务。exe 路径需带引号。
// --auto 参数：无 GUI 自动清理安全类别。

pub fn register(exe: &str, freq: &str, time: &str) -> Result<(), String> {
    let sc = match freq {
        "daily" => "DAILY",
        _ => "WEEKLY",
    };
    let task = format!("JunkCleanerAuto");
    let cmd = Command::new("schtasks")
        .args(["/Create", "/F", "/TN", &task, "/TR", &format!("\"{}\" --auto", exe), "/SC", sc, "/ST", time])
        .output()
        .map_err(|e| format!("schtasks 启动失败: {}", e))?;
    if cmd.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&cmd.stderr).trim().to_string())
    }
}

pub fn unregister() -> Result<(), String> {
    let cmd = Command::new("schtasks")
        .args(["/Delete", "/F", "/TN", "JunkCleanerAuto"])
        .output()
        .map_err(|e| format!("schtasks 启动失败: {}", e))?;
    if cmd.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&cmd.stderr).trim().to_string())
    }
}

pub fn is_registered() -> bool {
    let cmd = Command::new("schtasks")
        .args(["/Query", "/TN", "JunkCleanerAuto"])
        .output();
    match cmd {
        Ok(o) => o.status.success(),
        Err(_) => false,
    }
}
