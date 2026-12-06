use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JunkItem {
    pub path: String,
    pub size: u64,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanResult {
    pub removed: Vec<JunkItem>,
    pub freed_bytes: u64,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub items: Vec<JunkItem>,
    pub total_bytes: u64,
    pub cat_sizes: std::collections::HashMap<String, u64>,
}

// 系统关键路径白名单，绝不递归删除
const PROTECTED: &[&str] = &[
    r"C:\Windows\System32",
    r"C:\Windows\WinSxS",
    r"C:\Windows\SystemApps",
    r"C:\Windows\Servicing",
    r"C:\Program Files",
    r"C:\Program Files (x86)",
    r"C:\Windows\SoftwareDistribution\Download\*",
];

const MAX_ITEMS_PER_CAT: usize = 3000;

// 一键智能清理的安全类别（不含 recycle）
pub const SAFE_CATEGORIES: &[&str] = &[
    "temp", "winupdate", "browser", "thumb", "crashlog", "pkgcache", "oldlog", "tmpinstall",
];

pub fn scan(categories: &[String], whitelist: &[String]) -> ScanResult {
    let mut items = Vec::new();
    for cat in categories {
        match cat.as_str() {
            "temp" => scan_dirs(&temp_dirs(), "temp", &mut items),
            "winupdate" => scan_dirs(&[system_root().join("SoftwareDistribution\\Download")], "winupdate", &mut items),
            "browser" => scan_dirs(&browser_dirs(), "browser", &mut items),
            "recycle" => scan_recycle(&mut items),
            "thumb" => scan_dirs(&thumb_dirs(), "thumb", &mut items),
            "crashlog" => scan_dirs(&crashlog_dirs(), "crashlog", &mut items),
            "pkgcache" => scan_dirs(&pkgcache_dirs(), "pkgcache", &mut items),
            "oldlog" => scan_oldlogs(&mut items),
            "tmpinstall" => scan_dirs(&tmpinstall_dirs(), "tmpinstall", &mut items),
            _ => {}
        }
    }
    // 过滤白名单
    items.retain(|i| !is_whitelisted(&i.path, whitelist));
    let total: u64 = items.iter().map(|i| i.size).sum();
    let mut cat_sizes: std::collections::HashMap<String, u64> = std::collections::HashMap::new();
    for i in &items {
        *cat_sizes.entry(i.category.clone()).or_insert(0) += i.size;
    }
    ScanResult { items, total_bytes: total, cat_sizes }
}

pub fn clean(categories: &[String], whitelist: &[String]) -> CleanResult {
    let mut result = CleanResult {
        removed: vec![],
        freed_bytes: 0,
        errors: vec![],
    };

    if categories.iter().any(|c| c == "recycle") {
        match empty_recycle_bin() {
            Ok(()) => result.removed.push(JunkItem {
                path: "回收站 (所有盘)".into(),
                size: 0,
                category: "recycle".into(),
            }),
            Err(e) => result.errors.push(format!("回收站: {}", e)),
        }
    }

    let scanres = scan(categories, whitelist);
    let mut items = scanres.items;
    items.retain(|i| i.category != "recycle");

    for item in &items {
        let p = Path::new(&item.path);
        if is_protected(p) {
            result.errors.push(format!("跳过受保护路径: {}", item.path));
            continue;
        }
        match remove_path(p) {
            Ok(()) => {
                result.removed.push(item.clone());
                result.freed_bytes += item.size;
            }
            Err(e) => result.errors.push(format!("{}: {}", item.path, e)),
        }
    }
    result
}

fn temp_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(t) = std::env::var("TEMP") {
        v.push(PathBuf::from(t));
    }
    v.push(system_root().join("Temp"));
    v
}

fn tmpinstall_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(t) = std::env::var("TEMP") {
        v.push(PathBuf::from(t));
    }
    v
}

fn browser_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let chrome = PathBuf::from(&local).join(r"Google\Chrome\User Data");
        let edge = PathBuf::from(&local).join(r"Microsoft\Edge\User Data");
        for base in [chrome, edge] {
            if let Ok(rd) = fs::read_dir(&base) {
                for e in rd.flatten() {
                    let p = e.path();
                    for sub in ["Cache", "Code Cache", "GPUCache"] {
                        let c = p.join(sub);
                        if c.exists() {
                            v.push(c);
                        }
                    }
                }
            }
        }
        let ff = PathBuf::from(&local).join(r"Mozilla\Firefox\Profiles");
        if let Ok(rd) = fs::read_dir(&ff) {
            for e in rd.flatten() {
                let c = e.path().join("cache2");
                if c.exists() {
                    v.push(c);
                }
            }
        }
    }
    v
}

fn thumb_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let explorer = PathBuf::from(&local).join(r"Microsoft\Windows\Explorer");
        if explorer.exists() {
            v.push(explorer);
        }
    }
    v
}

fn crashlog_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let d = PathBuf::from(&local).join("CrashDumps");
        if d.exists() {
            v.push(d);
        }
    }
    v
}

fn pkgcache_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(home) = std::env::var("USERPROFILE") {
        let cargo = PathBuf::from(&home).join(".cargo\registry");
        if cargo.exists() {
            v.push(cargo);
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let npm = PathBuf::from(&appdata).join("npm-cache");
        if npm.exists() {
            v.push(npm);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let pip = PathBuf::from(&local).join(r"pip\cache");
        if pip.exists() {
            v.push(pip);
        }
    }
    v
}

// 旧日志文件：用户目录下 *.log/*.old/*.bak（限制深度，跳过受保护/白名单）
fn scan_oldlogs(out: &mut Vec<JunkItem>) {
    if let Ok(home) = std::env::var("USERPROFILE") {
        let root = PathBuf::from(&home);
        let mut count = 0usize;
        walk_oldlogs(&root, out, &mut count, 0);
    }
}

fn walk_oldlogs(dir: &Path, out: &mut Vec<JunkItem>, count: &mut usize, depth: usize) {
    if *count >= MAX_ITEMS_PER_CAT || depth > 4 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        if *count >= MAX_ITEMS_PER_CAT {
            return;
        }
        let p = e.path();
        let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        if p.is_dir() {
            // 跳过隐藏/系统目录
            if name.starts_with(".") || name == "node_modules" || name == "appdata" || name == "windows" {
                continue;
            }
            walk_oldlogs(&p, out, count, depth + 1);
        } else {
            let is_old = name.ends_with(".log") || name.ends_with(".old") || name.ends_with(".bak");
            if is_old {
                let size = file_size(&p);
                if size > 0 {
                    out.push(JunkItem { path: p.to_string_lossy().into_owned(), size, category: "oldlog".into() });
                    *count += 1;
                }
            }
        }
    }
}

fn scan_dirs(dirs: &[PathBuf], category: &str, out: &mut Vec<JunkItem>) {
    for dir in dirs {
        if !dir.exists() {
            continue;
        }
        let mut count = 0usize;
        collect_files(dir, category, out, &mut count);
    }
}

fn collect_files(dir: &Path, category: &str, out: &mut Vec<JunkItem>, count: &mut usize) {
    if *count >= MAX_ITEMS_PER_CAT {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        if *count >= MAX_ITEMS_PER_CAT {
            return;
        }
        let p = e.path();
        if p.is_dir() {
            collect_files(&p, category, out, count);
        } else {
            let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            // tmpinstall 只匹配临时安装残留
            if category == "tmpinstall" && !(name.ends_with(".tmp") || name.ends_with("~")) {
                continue;
            }
            let size = file_size(&p);
            if size > 0 {
                out.push(JunkItem {
                    path: p.to_string_lossy().into_owned(),
                    size,
                    category: category.to_string(),
                });
                *count += 1;
            }
        }
    }
}

fn file_size(p: &Path) -> u64 {
    fs::metadata(p).map(|m| m.len()).unwrap_or(0)
}

fn scan_recycle(out: &mut Vec<JunkItem>) {
    for drive in list_drives() {
        let bin = PathBuf::from(format!("{}:\\$Recycle.Bin", drive));
        if !bin.exists() {
            continue;
        }
        let mut total = 0u64;
        if let Ok(rd) = fs::read_dir(&bin) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    total += dir_size(&p);
                }
            }
        }
        if total > 0 {
            out.push(JunkItem {
                path: format!("回收站 ({}:)", drive),
                size: total,
                category: "recycle".into(),
            });
        }
    }
}

pub fn list_drives() -> Vec<char> {
    let mut v = Vec::new();
    for c in b'A'..=b'Z' {
        let root = format!("{}:\\", c as char);
        if Path::new(&root).exists() {
            v.push(c as char);
        }
    }
    v
}

fn system_root() -> PathBuf {
    std::env::var("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("C:\\Windows"))
}

fn dir_size(dir: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                total += dir_size(&p);
            } else {
                total += file_size(&p);
            }
        }
    }
    total
}

fn remove_path(p: &Path) -> std::io::Result<()> {
    if p.is_dir() {
        fs::remove_dir_all(p)
    } else {
        fs::remove_file(p)
    }
}

fn is_protected(p: &Path) -> bool {
    let s = p.to_string_lossy().to_lowercase();
    PROTECTED.iter().any(|pro| s.starts_with(&pro.to_lowercase()))
}

fn is_whitelisted(path: &str, whitelist: &[String]) -> bool {
    let s = path.to_lowercase();
    whitelist.iter().any(|w| {
        let w = w.trim().to_lowercase();
        !w.is_empty() && (s == w || s.starts_with(&format!("{}\\", w)) || s.starts_with(&format!("{}/", w)))
    })
}

#[cfg(windows)]
fn empty_recycle_bin() -> Result<(), String> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::SHEmptyRecycleBinW;
    unsafe {
        SHEmptyRecycleBinW(HWND::default(), None, 0).map_err(|e| format!("{:?}", e))?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn empty_recycle_bin() -> Result<(), String> {
    Ok(())
}
