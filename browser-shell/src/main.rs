#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod page;
mod registry;
mod server;
mod shell;
mod snapshot;
mod winhttp;
mod window;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn AttachConsole(pid: u32) -> i32;
    fn FreeConsole() -> i32;
}

const DETACHED_PROCESS: u32 = 0x0000_0008;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const PROG_ID: &str = "FastInkHTML";
const APP_DISPLAY_NAME: &str = "FastInk Browser";
const EGOLITE_PATH: &str = r"D:\egolite\Application\Current\ego.exe";

pub fn chrome_path() -> Option<String> {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let mut candidates = vec![format!(
        r"{}\ms-playwright\chromium-1255\chrome-win64\chrome.exe",
        local
    )];
    candidates.push(r"C:\Program Files\Google\Chrome\Application\chrome.exe".into());
    candidates.push(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe".into());
    candidates.into_iter().find(|p| std::path::Path::new(p).is_file())
}

fn port() -> u16 {
    std::env::var("FASTINK_BROWSER_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(server::DEFAULT_PORT)
}

fn app_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(base).join("FastInkBrowser")
}

fn normalize_url(value: &str) -> String {
    let v = value.trim();
    if v.is_empty() {
        return String::new();
    }
    if v.starts_with("http://") || v.starts_with("https://") || v.starts_with("file://") {
        return v.to_string();
    }
    if v.starts_with("//") {
        return format!("https:{}", v);
    }
    if let Some(colon) = v.find(':') {
        if colon > 0 && v[..colon].chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.') {
            return v.to_string();
        }
    }
    format!("https://{}", v)
}

fn ensure_server(port: u16) {
    if server::ping(port) {
        return;
    }
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return,
    };
    let mut cmd = Command::new(exe);
    cmd.arg("--serve")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    let _ = cmd.spawn();
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if server::ping(port) {
            return;
        }
        std::thread::sleep(Duration::from_millis(60));
    }
}

fn launch_chrome(url: &str, port: u16) -> Result<(), String> {
    let chrome = chrome_path().ok_or_else(|| "找不到 Chromium".to_string())?;
    let profile = app_dir().join("profile");
    let _ = fs::create_dir_all(&profile);
    let target = server::open_target(url, port);
    let mut cmd = Command::new(chrome);
    cmd.arg(format!("--app={}", target))
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--window-size=1280,920")
        .arg("--disable-features=Translate")
        .arg("--disk-cache-size=1048576")
        .arg("--disable-background-networking")
        .arg("--disable-component-update")
        .arg("--disable-sync")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    cmd.spawn().map_err(|e| format!("启动 Chromium 失败: {e}"))?;
    Ok(())
}

fn chrome_args(profile: &std::path::Path) -> Vec<String> {
    vec![
        format!("--user-data-dir={}", profile.display()),
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
        "--window-size=1280,920".into(),
        "--disable-features=Translate".into(),
        "--disk-cache-size=1048576".into(),
        "--disable-background-networking".into(),
        "--disable-component-update".into(),
        "--disable-sync".into(),
    ]
}

fn prewarm_chrome() -> Result<(), String> {
    let chrome = chrome_path().ok_or_else(|| "找不到 Chromium".to_string())?;
    let profile = app_dir().join("profile");
    let _ = fs::create_dir_all(&profile);
    let mut cmd = Command::new(chrome);
    cmd.args(chrome_args(&profile))
        .arg("--no-startup-window")
        .arg("--keep-alive-for-test")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    cmd.spawn().map_err(|e| format!("预热 Chromium 失败: {e}"))?;
    Ok(())
}

fn prewarm_reg_key() -> (&'static str, &'static str) {
    (r"Software\Microsoft\Windows\CurrentVersion\Run", "FastInkPrewarm")
}

fn install_prewarm(exe: &str) -> Result<(), String> {
    let (key, name) = prewarm_reg_key();
    registry::set_string(
        registry::HKCU,
        key,
        Some(name),
        &format!("\"{}\" --prewarm", exe),
    )
}

fn remove_prewarm() {
    let (key, name) = prewarm_reg_key();
    registry::delete_value(registry::HKCU, key, name);
}

pub fn launch_chrome_raw(url: &str) -> Result<(), String> {
    let chrome = chrome_path().ok_or_else(|| "找不到 Chromium".to_string())?;
    let profile = app_dir().join("profile");
    let _ = fs::create_dir_all(&profile);
    let mut cmd = Command::new(chrome);
    cmd.arg(format!("--app={}", url))
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--window-size=1280,920")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    cmd.spawn().map_err(|e| format!("启动 Chromium 失败: {e}"))?;
    Ok(())
}

fn reg_exists(key: &str) -> bool {
    Command::new("reg")
        .args(["query", key])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn delete_user_choice() {
    for proto in ["http", "https"] {
        registry::delete_tree(
            registry::HKCU,
            &format!("Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\{}\\UserChoice", proto),
        );
    }
}

fn set_protocol(proto: &str, command: &str, icon: &str) -> Result<(), String> {
    let base = format!("Software\\Classes\\{}", proto);
    registry::set_string(registry::HKCU, &base, Some("URL Protocol"), "")?;
    registry::set_string(registry::HKCU, &format!("{}\\DefaultIcon", base), None, icon)?;
    registry::set_string(
        registry::HKCU,
        &format!("{}\\shell\\open\\command", base),
        None,
        command,
    )?;
    Ok(())
}

fn install() -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("无法定位当前程序: {e}"))?
        .display()
        .to_string();
    let chrome = chrome_path().ok_or_else(|| "找不到本机 Chromium".to_string())?;
    let command = format!("\"{}\" \"%1\"", exe);
    let icon = format!("{},0", exe);

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup_dir = app_dir().join("backups").join(format!("{}", stamp));
    fs::create_dir_all(&backup_dir).map_err(|e| format!("创建备份目录失败: {e}"))?;
    let keys = [
        ("hkcu-http.reg", r"HKCU\Software\Classes\http"),
        ("hkcu-https.reg", r"HKCU\Software\Classes\https"),
        ("hkcu-fastinkhtml.reg", r"HKCU\Software\Classes\FastInkHTML"),
        ("hkcu-fastinkbrowser.reg", r"HKCU\Software\FastInkBrowser"),
        ("hkcu-registeredapplications.reg", r"HKCU\Software\RegisteredApplications"),
        (
            "hkcu-urlassoc-http.reg",
            r"HKCU\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\http",
        ),
        (
            "hkcu-urlassoc-https.reg",
            r"HKCU\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https",
        ),
        ("hklm-http.reg", r"HKLM\Software\Classes\http"),
        ("hklm-https.reg", r"HKLM\Software\Classes\https"),
    ];
    let mut backed = Vec::new();
    for (file, key) in keys {
        if reg_exists(key) {
            let out = backup_dir.join(file);
            let ok = Command::new("reg")
                .args(["export", key, &out.display().to_string(), "/y"])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok {
                backed.push(key.to_string());
            }
        }
    }
    println!("已备份注册表到: {}", backup_dir.display());
    println!("  导出项: {}", backed.join(", "));

    let classes = format!("Software\\Classes\\{}", PROG_ID);
    registry::set_string(registry::HKCU, &classes, None, "FastInk HTML Document")?;
    registry::set_string(registry::HKCU, &format!("{}\\DefaultIcon", classes), None, &icon)?;
    registry::set_string(registry::HKCU, &format!("{}\\Application", classes), Some("ApplicationName"), APP_DISPLAY_NAME)?;
    registry::set_string(
        registry::HKCU,
        &format!("{}\\Application", classes),
        Some("ApplicationDescription"),
        "FastInk snapshot browser shell",
    )?;
    registry::set_string(registry::HKCU, &format!("{}\\Application", classes), Some("ApplicationIcon"), &icon)?;
    registry::set_string(
        registry::HKCU,
        &format!("{}\\Application", classes),
        Some("AppUserModelId"),
        "FastInk.Browser",
    )?;
    registry::set_string(registry::HKCU, &format!("{}\\shell\\open\\command", classes), None, &command)?;

    let cap = "Software\\FastInkBrowser\\Capabilities";
    registry::set_string(registry::HKCU, cap, Some("ApplicationName"), APP_DISPLAY_NAME)?;
    registry::set_string(
        registry::HKCU,
        cap,
        Some("ApplicationDescription"),
        "FastInk snapshot browser shell",
    )?;
    registry::set_string(registry::HKCU, cap, Some("ApplicationIcon"), &icon)?;
    registry::set_string(
        registry::HKCU,
        &format!("{}\\URLAssociations", cap),
        Some("http"),
        PROG_ID,
    )?;
    registry::set_string(
        registry::HKCU,
        &format!("{}\\URLAssociations", cap),
        Some("https"),
        PROG_ID,
    )?;

    registry::set_string(
        registry::HKCU,
        "Software\\RegisteredApplications",
        Some(APP_DISPLAY_NAME),
        "Software\\FastInkBrowser\\Capabilities",
    )?;

    set_protocol("http", &command, &icon)?;
    set_protocol("https", &command, &icon)?;
    delete_user_choice();
    install_prewarm(&exe)?;
    ensure_server(port());
    let _ = prewarm_chrome();

    println!();
    println!("已把 http/https 指向 FastInk 浏览器外壳:");
    println!("  {}", command);
    println!("ProgId: {}", PROG_ID);
    println!();
    println!("首次生效请在『设置 -> 应用 -> 默认应用 -> 按协议选择默认应用』把 HTTP、HTTPS 选成 FastInk Browser；");
    println!("或者直接点开一个 http 链接，在『打开方式』里选 FastInk Browser 并勾选『始终使用』。");
    println!("恢复: fastink-browser.exe --restore chromium   （或 egolite / backup <备份目录>）");
    Ok(())
}

fn restore(target: &str, extra: Option<&str>) -> Result<(), String> {
    remove_prewarm();
    match target {
        "chromium" => {
            let chrome = extra
                .map(|s| s.to_string())
                .or_else(chrome_path)
                .ok_or_else(|| "找不到 Chromium".to_string())?;
            let cmd = format!("\"{}\" \"%1\"", chrome);
            let icon = format!("{},0", chrome);
            set_protocol("http", &cmd, &icon)?;
            set_protocol("https", &cmd, &icon)?;
            delete_user_choice();
            println!("http/https 已恢复为 Chromium: {}", cmd);
        }
        "egolite" => {
            let path = extra.unwrap_or(EGOLITE_PATH);
            if !std::path::Path::new(path).is_file() {
                return Err(format!("找不到 Ego lite: {}", path));
            }
            let cmd = format!("\"{}\" \"%1\"", path);
            let icon = format!("{},0", path);
            set_protocol("http", &cmd, &icon)?;
            set_protocol("https", &cmd, &icon)?;
            delete_user_choice();
            println!("http/https 已恢复为 Ego lite: {}", cmd);
        }
        "backup" => {
            let dir = match extra {
                Some(d) => PathBuf::from(d),
                None => {
                    let root = app_dir().join("backups");
                    let mut dirs: Vec<PathBuf> = fs::read_dir(&root)
                        .map_err(|e| format!("没有找到备份目录 {}: {e}", root.display()))?
                        .filter_map(|e| e.ok().map(|e| e.path()))
                        .filter(|p| p.is_dir())
                        .collect();
                    dirs.sort();
                    dirs.pop().ok_or_else(|| "备份目录为空".to_string())?
                }
            };
            let mut files: Vec<PathBuf> = fs::read_dir(&dir)
                .map_err(|e| format!("备份目录不可读: {e}"))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().map(|e| e == "reg").unwrap_or(false))
                .collect();
            files.sort();
            for f in files {
                let status = Command::new("reg").args(["import", &f.display().to_string()]).status();
                println!(
                    "导入 {} -> {}",
                    f.file_name().unwrap_or_default().to_string_lossy(),
                    status.map(|s| s.code().unwrap_or(-1)).unwrap_or(-1)
                );
            }
            delete_user_choice();
            println!("已按备份目录恢复: {}", dir.display());
        }
        other => return Err(format!("未知恢复目标: {}", other)),
    }
    Ok(())
}

fn print_help() {
    println!(
        "FastInk 浏览器外壳\n\
         \n\
         用法:\n\
         \x20 fastink-browser.exe <url> [<url>...]      用原生 FastInk 窗口打开链接\n\
         \x20 fastink-browser.exe --chromium <url>      用 Chromium 壳(HTML 快照)打开\n\
         \x20 fastink-browser.exe --serve               只运行本地快照服务 (127.0.0.1:{})\n\
         \x20 fastink-browser.exe --prewarm             预热本地服务与 Chromium 进程（登录时自动跑）\n\
         \x20 fastink-browser.exe --install             备份注册表并注册为 http/https 默认浏览器\n\
         \x20 fastink-browser.exe --restore chromium    恢复为 Chromium\n\
         \x20 fastink-browser.exe --restore egolite     恢复为 Ego lite\n\
         \x20 fastink-browser.exe --restore backup [目录] 按最近一次备份恢复",
        server::DEFAULT_PORT
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        unsafe {
            AttachConsole(0xFFFF_FFFF);
        }
    }
    let port = port();
    if args.is_empty() {
        window::run_window(String::new());
        return;
    }
    match args[0].as_str() {
        "--serve" => server::run(port),
        "--install" => {
            if let Err(e) = install() {
                eprintln!("安装失败: {}", e);
                std::process::exit(1);
            }
        }
        "--restore" => {
            let target = args.get(1).map(|s| s.as_str()).unwrap_or("chromium");
            let extra = args.get(2).map(|s| s.as_str());
            if let Err(e) = restore(target, extra) {
                eprintln!("恢复失败: {}", e);
                std::process::exit(1);
            }
        }
        "--prewarm" => {
            ensure_server(port);
            if let Err(e) = prewarm_chrome() {
                eprintln!("{}", e);
                std::process::exit(1);
            }
        }
        "--fetch" => {
            let url = args.get(1).map(|s| s.as_str()).unwrap_or("");
            match winhttp::fetch(url, 15000) {
                Ok(f) => {
                    println!("status={} ctype={} bytes={}", f.status, f.content_type, f.body.len());
                    let text = winhttp::decode_text(&f.body, &f.content_type);
                    println!("chars={}", text.chars().count());
                    let doc = snapshot::parse_doc(&text, url);
                    println!("title={} blocks={}", doc.title, doc.blocks.len());
                    let html = page::render_open_page(url, port);
                    println!("page bytes={}", html.len());
                }
                Err(e) => eprintln!("err {}", e),
            }
        }
        "--help" | "-h" | "/?" => print_help(),
        "--chromium" => {
            let url = args.get(1).map(|s| normalize_url(s)).unwrap_or_default();
            ensure_server(port);
            if let Err(e) = launch_chrome(&url, port) {
                eprintln!("{}", e);
                std::process::exit(1);
            }
        }
        _ => {
            let urls: Vec<String> = args
                .iter()
                .filter(|a| !a.starts_with("--"))
                .map(|a| normalize_url(a))
                .filter(|a| !a.is_empty())
                .collect();
            let first = urls.first().cloned().unwrap_or_default();
            window::run_window(first);
        }
    }
    unsafe {
        FreeConsole();
    }
}
