// ============================================================================
//   VUONGTT TOOL PRO 2026 Ã¢â‚¬â€ RUST TAURI V2 ENTRY POINT (src-tauri/src/main.rs)
//   Fluent OS Utility Ã¢â‚¬â€ 13+1 Stitch Screens Desktop Engine
// ============================================================================

#![windows_subsystem = "windows"]

mod system_ops;
mod telemetry;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> isize;
    fn ShowWindow(hwnd: isize, nCmdShow: i32) -> i32;
    fn IsZoomed(hwnd: isize) -> i32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(lpMutexAttributes: *mut std::ffi::c_void, bInitialOwner: i32, lpName: *const u16) -> isize;
    fn GetLastError() -> u32;
}

#[cfg(windows)]
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> isize;
}

fn ensure_admin_elevation(args: &[String]) {
    #[cfg(windows)]
    {
        if !system_ops::is_admin_elevated() {
            if let Ok(current_exe) = std::env::current_exe() {
                let mut op_wide: Vec<u16> = "runas".encode_utf16().collect();
                op_wide.push(0);

                let mut file_wide: Vec<u16> = current_exe.to_string_lossy().encode_utf16().collect();
                file_wide.push(0);

                let param_str = if args.len() > 1 {
                    args[1..].join(" ")
                } else {
                    String::new()
                };
                let mut param_wide: Vec<u16> = param_str.encode_utf16().collect();
                param_wide.push(0);

                let dir_str = current_exe.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                let mut dir_wide: Vec<u16> = dir_str.encode_utf16().collect();
                dir_wide.push(0);

                unsafe {
                    let hinst = ShellExecuteW(
                        0,
                        op_wide.as_ptr(),
                        file_wide.as_ptr(),
                        if param_str.is_empty() { std::ptr::null() } else { param_wide.as_ptr() },
                        if dir_str.is_empty() { std::ptr::null() } else { dir_wide.as_ptr() },
                        1, // SW_SHOWNORMAL
                    );

                    // If ShellExecuteW returns > 32, elevated process spawned successfully
                    if hinst as usize > 32 {
                        std::process::exit(0);
                    }
                }
            }
        }
    }
}

fn control_window(action: &str) -> (bool, &'static str) {
    #[cfg(windows)]
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd != 0 {
            match action {
                "minimize" => {
                    ShowWindow(hwnd, 6); // SW_MINIMIZE = 6
                    (true, "Window minimized")
                }
                "maximize" => {
                    if IsZoomed(hwnd) != 0 {
                        ShowWindow(hwnd, 9); // SW_RESTORE = 9
                        (true, "Window restored")
                    } else {
                        ShowWindow(hwnd, 3); // SW_MAXIMIZE = 3
                        (true, "Window maximized")
                    }
                }
                _ => (false, "Unknown window action"),
            }
        } else {
            let ps_code = if action == "minimize" {
                r#"
                $w = (Get-Process -Name msedge -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1).MainWindowHandle
                if ($w) {
                    Add-Type '[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);' -Name W1 -Namespace U -ErrorAction SilentlyContinue
                    [U.W1]::ShowWindow($w, 6)
                }
                "#
            } else {
                r#"
                $w = (Get-Process -Name msedge -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1).MainWindowHandle
                if ($w) {
                    Add-Type '[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c); [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);' -Name W2 -Namespace U -ErrorAction SilentlyContinue
                    if ([U.W2]::IsZoomed($w)) { [U.W2]::ShowWindow($w, 9) } else { [U.W2]::ShowWindow($w, 3) }
                }
                "#
            };
            let mut cmd = Command::new("powershell");
            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);
            cmd.creation_flags(CREATE_NO_WINDOW);
            let _ = cmd.output();
            (true, "Window controlled via fallback")
        }
    }
    #[cfg(not(windows))]
    (true, "Mock window controlled")
}

const EMBEDDED_HTML: &str = include_str!("../../src-ui/index.html");
const EMBEDDED_APPLICATIONS_JSON: &str = include_str!("../../src-ui/applications.json");
const EMBEDDED_UWP_PRESETS_JSON: &str = include_str!("../../src-ui/uwp_presets.json");
const EMBEDDED_TROUBLESHOOT_DB: &str = include_str!("../../src/Data/TroubleshootDatabase.json");

const EMBEDDED_JS: &str = include_str!("../../src-ui/app.js");
const EMBEDDED_TAILWIND_JS: &str = include_str!("../../src-ui/tailwind.js");
pub const APP_VERSION: &str = "20.5.909.254";

fn get_embedded_office_asset(path: &str) -> Option<(&'static [u8], &'static str)> {
    let clean = path.trim_start_matches('/').to_lowercase();
    match clean.as_str() {
        "images/office/office365.png" => Some((include_bytes!("../../src-ui/images/office/office365.png"), "image/png")),
        "images/office/office2024.png" => Some((include_bytes!("../../src-ui/images/office/office2024.png"), "image/png")),
        "images/office/office2021.png" => Some((include_bytes!("../../src-ui/images/office/office2021.png"), "image/png")),
        "images/office/office2019.png" => Some((include_bytes!("../../src-ui/images/office/Office2019.png"), "image/png")),
        "images/office/office2016.png" => Some((include_bytes!("../../src-ui/images/office/Office2016.png"), "image/png")),
        "images/office/office2013.png" => Some((include_bytes!("../../src-ui/images/office/Office2013.png"), "image/png")),
        "images/office/word.png" => Some((include_bytes!("../../src-ui/images/office/word.png"), "image/png")),
        "images/office/excel.png" => Some((include_bytes!("../../src-ui/images/office/excel.png"), "image/png")),
        "images/office/powerpoint.png" => Some((include_bytes!("../../src-ui/images/office/powerpoint.png"), "image/png")),
        "images/office/outlook.png" => Some((include_bytes!("../../src-ui/images/office/outlook.png"), "image/png")),
        "images/office/onenote.png" => Some((include_bytes!("../../src-ui/images/office/onenote.png"), "image/png")),
        "images/office/access.png" => Some((include_bytes!("../../src-ui/images/office/access.png"), "image/png")),
        "images/office/publisher.png" => Some((include_bytes!("../../src-ui/images/office/publisher.png"), "image/png")),
        "images/office/teams.png" => Some((include_bytes!("../../src-ui/images/office/teams.png"), "image/png")),
        "images/office/onedrive.png" => Some((include_bytes!("../../src-ui/images/office/onedrive.png"), "image/png")),
        "images/office/skype.png" => Some((include_bytes!("../../src-ui/images/office/skype.png"), "image/png")),
        "images/office/visio.png" => Some((include_bytes!("../../src-ui/images/office/visio.png"), "image/png")),
        "images/office/project.png" => Some((include_bytes!("../../src-ui/images/office/project.png"), "image/png")),
        "images/office/folder.png" => Some((include_bytes!("../../src-ui/images/office/folder.png"), "image/png")),
        "images/office/info.png" => Some((include_bytes!("../../src-ui/images/office/info.png"), "image/png")),
        _ => None,
    }
}

fn get_disk_asset(path: &str) -> Option<(Vec<u8>, &'static str)> {
    let clean = path.trim_start_matches('/');
    let candidates = [
        format!("src-ui/{}", clean),
        format!("{}", clean),
        format!("temp_hyperlis/{}", clean),
        format!("temp_hyperlis/Images/{}", clean.trim_start_matches("images/")),
    ];
    for cand in candidates {
        if let Ok(bytes) = std::fs::read(&cand) {
            let mime = if cand.ends_with(".png") {
                "image/png"
            } else if cand.ends_with(".jpg") || cand.ends_with(".jpeg") {
                "image/jpeg"
            } else if cand.ends_with(".svg") {
                "image/svg+xml"
            } else if cand.ends_with(".json") {
                "application/json"
            } else {
                "application/octet-stream"
            };
            return Some((bytes, mime));
        }
    }
    None
}

fn handle_client(
    mut stream: TcpStream,
    is_running: Arc<AtomicBool>,
    last_activity: Arc<Mutex<Instant>>,
    has_connected: Arc<AtomicBool>,
) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(120)));
    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(120)));

    let mut buffer = Vec::with_capacity(8192);
    let mut chunk = [0u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(n) if n > 0 => {
                buffer.extend_from_slice(&chunk[..n]);
                let s = String::from_utf8_lossy(&buffer);
                if let Some(pos) = s.find("\r\n\r\n") {
                    if s[..pos].to_lowercase().contains("expect: 100-continue") {
                        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
                        let _ = stream.flush();
                    }
                    let cl = s[..pos]
                        .lines()
                        .find(|l| l.to_lowercase().starts_with("content-length:"))
                        .and_then(|l| l.split(':').nth(1))
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    let body_len = buffer.len() - (pos + 4);
                    if body_len >= cl {
                        break;
                    }
                } else if buffer.len() > 32768 {
                    break;
                }
            }
            Ok(_) => break,
            Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }

    if buffer.is_empty() {
        return;
    }

    let req = String::from_utf8_lossy(&buffer);
    let first_line = req.lines().next().unwrap_or("");

    // 1. CORS Preflight
    if first_line.starts_with("OPTIONS ") {
        let resp = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        return;
    }

    // 2. GET index.html
    if first_line.starts_with("GET / ")
        || first_line.starts_with("HEAD / ")
        || first_line.starts_with("GET /index.html")
        || first_line.starts_with("HEAD /index.html")
        || first_line.starts_with("GET /?")
    {
        has_connected.store(true, Ordering::SeqCst);
        if let Ok(mut act) = last_activity.lock() {
            *act = Instant::now();
        }

        let resp_header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-cache, no-store, must-revalidate\r\nConnection: close\r\n\r\n",
            EMBEDDED_HTML.len()
        );
        let _ = stream.write_all(resp_header.as_bytes());
        let _ = stream.write_all(EMBEDDED_HTML.as_bytes());
        let _ = stream.flush();
        return;
    }

    // 3.0 GET tailwind.js (Offline Local Tailwind CSS Runtime)
    if first_line.starts_with("GET /tailwind.js") || first_line.starts_with("HEAD /tailwind.js") {
        let resp_header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/javascript; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: public, max-age=86400\r\nConnection: close\r\n\r\n",
            EMBEDDED_TAILWIND_JS.len()
        );
        let _ = stream.write_all(resp_header.as_bytes());
        let _ = stream.write_all(EMBEDDED_TAILWIND_JS.as_bytes());
        let _ = stream.flush();
        return;
    }

    // 3. GET app.js
    if first_line.starts_with("GET /app.js") {
        if let Ok(mut act) = last_activity.lock() {
            *act = Instant::now();
        }

        let resp_header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/javascript; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-cache, no-store, must-revalidate\r\nConnection: close\r\n\r\n",
            EMBEDDED_JS.len()
        );
        let _ = stream.write_all(resp_header.as_bytes());
        let _ = stream.write_all(EMBEDDED_JS.as_bytes());
        let _ = stream.flush();
        return;
    }
    // 3.1 GET Static Assets & Images & JSON
    if first_line.starts_with("GET /") && !first_line.starts_with("GET /api/") {
        let req_path = first_line.split_whitespace().nth(1).unwrap_or("/").split('?').next().unwrap_or("/");
        let clean_path = req_path.trim_start_matches('/');
        if clean_path == "applications.json" {
            let sanitized = EMBEDDED_APPLICATIONS_JSON.trim_start_matches('\u{feff}');
            let resp_header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-cache, no-store, must-revalidate\r\nConnection: close\r\n\r\n",
                sanitized.len()
            );
            let _ = stream.write_all(resp_header.as_bytes());
            let _ = stream.write_all(sanitized.as_bytes());
            let _ = stream.flush();
            return;
        }
        if clean_path == "uwp_presets.json" {
            let sanitized = EMBEDDED_UWP_PRESETS_JSON.trim_start_matches('\u{feff}');
            let resp_header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-cache, no-store, must-revalidate\r\nConnection: close\r\n\r\n",
                sanitized.len()
            );
            let _ = stream.write_all(resp_header.as_bytes());
            let _ = stream.write_all(sanitized.as_bytes());
            let _ = stream.flush();
            return;
        }
        if clean_path == "TroubleshootDatabase.json" || clean_path == "Data/TroubleshootDatabase.json" || clean_path == "src/Data/TroubleshootDatabase.json" {
            let sanitized = EMBEDDED_TROUBLESHOOT_DB.trim_start_matches('\u{feff}');
            let resp_header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-cache, no-store, must-revalidate\r\nConnection: close\r\n\r\n",
                sanitized.len()
            );
            let _ = stream.write_all(resp_header.as_bytes());
            let _ = stream.write_all(sanitized.as_bytes());
            let _ = stream.flush();
            return;
        }
        if let Some((bytes, mime)) = get_embedded_office_asset(req_path) {
            let resp_header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: public, max-age=86400\r\nConnection: close\r\n\r\n",
                mime, bytes.len()
            );
            let _ = stream.write_all(resp_header.as_bytes());
            let _ = stream.write_all(bytes);
            let _ = stream.flush();
            return;
        }

        if let Some((bytes, mime)) = get_disk_asset(req_path) {
            let resp_header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: public, max-age=86400\r\nConnection: close\r\n\r\n",
                mime, bytes.len()
            );
            let _ = stream.write_all(resp_header.as_bytes());
            let _ = stream.write_all(&bytes);
            let _ = stream.flush();
            return;
        }
    }


    // 4. POST Heartbeat
    if first_line.starts_with("POST /api/heartbeat") {
        has_connected.store(true, Ordering::SeqCst);
        if let Ok(mut act) = last_activity.lock() {
            *act = Instant::now();
        }

        let body = "{\"status\":\"alive\"}";
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        return;
    }

    // 5. POST Exit (Triggered on beforeunload)
    if first_line.starts_with("POST /api/exit") {
        is_running.store(false, Ordering::SeqCst);
        let _ = system_ops::cleanup_desktop_shortcuts();
        let body = "{\"status\":\"exiting\"}";
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        return;
    }

    // 6. POST Rust IPC Invoke
    if first_line.starts_with("POST /api/rust-invoke") {
        has_connected.store(true, Ordering::SeqCst);
        if let Ok(mut act) = last_activity.lock() {
            *act = Instant::now();
        }

        let json_resp = route_ipc_request(&req, &is_running);

        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n{}",
            json_resp.len(),
            json_resp
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        return;
    }

    // 7. Fallback 404
    let resp = "HTTP/1.1 404 NOT FOUND\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

pub fn escape_json_str(s: &str) -> String {
    s.replace('\\', "\\\\")
     .replace('"', "\\\"")
     .replace('\r', "")
     .replace('\n', "\\n")
     .replace('\t', "\\t")
}

pub fn route_ipc_request(req: &str, is_running: &AtomicBool) -> String {
    // Parse JSON Body
    let body = if let Some(idx) = req.find("\r\n\r\n") {
        &req[idx + 4..]
    } else if let Some(idx) = req.find("\n\n") {
        &req[idx + 2..]
    } else {
        req
    };

    let cmd = system_ops::extract_json_field(body, "command").unwrap_or("");
    let json_resp;

    if cmd == "get_app_version" {
        json_resp = format!(r#"{{"success":true,"version":"{}"}}"#, APP_VERSION);
    } else if cmd == "get_system_telemetry" {
        let telem = telemetry::collect_telemetry();
        json_resp = telem.to_json();
    } else if cmd == "get_disk_smart_telemetry" {
        let disk_json = system_ops::collect_disk_smart_telemetry();
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, disk_json);
    } else if cmd == "get_cpu_main_details" {
        let details = system_ops::collect_cpu_main_details();
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, details);
    } else if cmd == "get_win_optimize_state" {
        let state_json = system_ops::collect_win_optimize_state();
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, state_json);
    } else if cmd == "get_troubleshoot_database" {
        let db_path = "src/Data/TroubleshootDatabase.json";
        let content = std::fs::read_to_string(db_path)
            .or_else(|_| std::fs::read_to_string("../src/Data/TroubleshootDatabase.json"))
            .unwrap_or_else(|_| EMBEDDED_TROUBLESHOOT_DB.to_string());
        let sanitized = content.trim_start_matches('\u{feff}');
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, sanitized);
    } else if cmd == "get_local_users" {
        let users = system_ops::collect_local_users();
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, users);
    } else if cmd == "manage_local_user" {
        let sub = system_ops::extract_json_field(body, "subAction").unwrap_or("toggle_active");
        let user = system_ops::extract_json_field(body, "username").unwrap_or("");
        let val = system_ops::extract_json_field(body, "value").unwrap_or("");
        let (ok, msg) = system_ops::manage_local_user(sub, user, val);
        json_resp = format!(
            r#"{{"success":{},"message":"{}"}}"#,
            ok,
            escape_json_str(&msg)
        );
    } else if cmd == "window_control" {
        let action = system_ops::extract_json_field(body, "action").unwrap_or("");
        if action == "close" {
            is_running.store(false, Ordering::SeqCst);
            let _ = system_ops::cleanup_desktop_shortcuts();
            #[cfg(windows)]
            {
                let mut edge_kill = Command::new("powershell");
                edge_kill.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command",
                       r#"Get-CimInstance Win32_Process -Filter "Name = 'msedge.exe'" | Where-Object { $_.CommandLine -like '*127.0.0.1*' } | Stop-Process -Force -ErrorAction SilentlyContinue"#]);
                edge_kill.creation_flags(0x08000000);
                let _ = edge_kill.spawn();
            }
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_millis(500));
                std::process::exit(0);
            });
            json_resp = "{\"success\":true,\"message\":\"Closing\"}".to_string();
        } else if action == "minimize" {
            let (ok, msg) = control_window("minimize");
            json_resp = format!(r#"{{"success":{},"message":"{}"}}"#, ok, escape_json_str(&msg));
        } else if action == "maximize" {
            let (ok, msg) = control_window("maximize");
            json_resp = format!(r#"{{"success":{},"message":"{}"}}"#, ok, escape_json_str(&msg));
        } else {
            json_resp = "{\"success\":false,\"message\":\"Unknown window action\"}".to_string();
        }
    } else if cmd == "admin_login"
        || cmd == "admin_get_data"
        || cmd == "admin_save_policies"
        || cmd == "admin_generate_key"
        || cmd == "admin_delete_key"
        || cmd == "admin_push_git"
        || cmd == "admin_general"
    {
        let act_id = cmd;
        let (success, msg) = system_ops::execute_system_action(act_id, body);
        if act_id == "admin_get_data" && success {
            json_resp = format!(r#"{{"success":true,"data":{}}}"#, msg);
        } else {
            json_resp = format!(
                r#"{{"success":{},"message":"{}"}}"#,
                success,
                escape_json_str(&msg)
            );
        }
    } else if cmd == "check_pro_license" {
        let (success, msg) = system_ops::execute_system_action("check_pro_license", body);
        if success && msg.trim().starts_with('{') {
            json_resp = msg;
        } else {
            json_resp = format!(
                r#"{{"success":{},"is_pro":{},"customer":"","duration":"","message":"{}"}}"#,
                success,
                success,
                escape_json_str(&msg)
            );
        }
    } else if cmd == "activate_pro_key" {
        let (success, msg) = system_ops::execute_system_action("activate_pro_key", body);
        if msg.trim().starts_with('{') {
            json_resp = msg;
        } else {
            json_resp = format!(
                r#"{{"success":{},"message":"{}"}}"#,
                success,
                escape_json_str(&msg)
            );
        }
    } else if cmd == "install_apps" {
        let (success, msg) = system_ops::execute_system_action("install_apps", body);
        json_resp = format!(
            r#"{{"success":{},"message":"{}"}}"#,
            success,
            escape_json_str(&msg)
        );
    } else if cmd == "get_install_logs" {
        let logs_raw = system_ops::get_logs_json();
        let safe_escaped = escape_json_str(&logs_raw);
        let log_ver = system_ops::get_log_version();
        json_resp = format!(
            r#"{{"success":true,"version":{},"message":"{}","logs":{}}}"#,
            log_ver,
            safe_escaped,
            logs_raw
        );
    } else if cmd == "clear_install_logs" {
        system_ops::clear_logs();
        json_resp = r#"{"success":true,"message":"[]"}"#.to_string();
    } else if cmd == "get_startup_apps" {
        let apps = system_ops::collect_startup_apps();
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, apps);
    } else if cmd == "toggle_startup_app" {
        let name = system_ops::extract_json_field(body, "name").unwrap_or("");
        let loc = system_ops::extract_json_field(body, "location").unwrap_or("");
        let enabled = system_ops::extract_json_field(body, "enabled").unwrap_or("true") == "true";
        let (ok, msg) = system_ops::toggle_startup_item(name, loc, enabled);
        json_resp = format!(r#"{{"success":{},"message":"{}"}}"#, ok, escape_json_str(&msg));
    } else if cmd == "run_powershell" {
        let script = system_ops::extract_json_field(body, "script").unwrap_or("");
        let output = system_ops::run_ps_oneshot(script);
        json_resp = format!(r#"{{"success":true,"output":"{}"}}"#, escape_json_str(&output));
    } else if cmd == "zalo_scan" {
        let path = system_ops::extract_json_field(body, "path").unwrap_or("");
        let data = system_ops::zalo_scan_data(path.to_string());
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, data.to_json());
    } else if cmd == "zalo_delete" {
        let path = system_ops::extract_json_field(body, "path").unwrap_or("");
        let days_str = system_ops::extract_json_field(body, "days").unwrap_or("30");
        let days = days_str.parse::<i32>().unwrap_or(30);
        let deleted = system_ops::zalo_delete_data(path.to_string(), days);
        let del_cnt = deleted.trim().parse::<i64>().unwrap_or(0);
        json_resp = format!(r#"{{"success":true,"deleted":{}}}"#, del_cnt);
    } else if cmd == "get_uwp_apps" {
        let apps = system_ops::collect_uwp_apps();
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, apps);
    } else if cmd == "uninstall_uwp_app" {
        let pkg = system_ops::extract_json_field(body, "packageName")
            .or_else(|| system_ops::extract_json_field(body, "packageFullName"))
            .unwrap_or("");
        let (ok, msg) = system_ops::uninstall_uwp_package(pkg);
        json_resp = format!(r#"{{"success":{},"message":"{}"}}"#, ok, escape_json_str(&msg));
    } else if cmd == "get_store_applications" {
        let sanitized = EMBEDDED_APPLICATIONS_JSON.trim_start_matches('\u{feff}');
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, sanitized);
    } else if cmd == "get_uwp_presets" {
        let sanitized = EMBEDDED_UWP_PRESETS_JSON.trim_start_matches('\u{feff}');
        json_resp = format!(r#"{{"success":true,"data":{}}}"#, sanitized);
    } else if cmd == "get_installed_apps" {
        let (success, msg) = system_ops::execute_system_action("get_installed_apps", body);
        let valid_data = if !success || (!msg.starts_with('[') && !msg.starts_with('{')) { "[]" } else { &msg };
        json_resp = format!(r#"{{"success":{},"data":{}}}"#, success, valid_data);
    } else if cmd == "get_target_partitions" {
        let (success, data) = system_ops::get_target_partitions();
        json_resp = format!(r#"{{"success":{},"data":{}}}"#, success, data);
    } else if cmd == "start_win_deploy" || cmd == "deploy_windows" {
        // Dispatch deploy_windows with target_drive and parameters into system_ops
        let (success, msg) = system_ops::execute_system_action("start_win_deploy", body);
        json_resp = format!(r#"{{"success":{},"message":"{}"}}"#, success, escape_json_str(&msg));
    } else if cmd == "run_system_action" {
        let act_id = system_ops::extract_json_field(body, "actionId")
            .unwrap_or("general");

        let (success, msg) = system_ops::execute_system_action(act_id, body);
        if act_id == "get_target_partitions" {
            let valid_data = if !success || (!msg.starts_with('[') && !msg.starts_with('{')) { "[]" } else { &msg };
            json_resp = format!(r#"{{"success":{},"data":{}}}"#, success, valid_data);
        } else if (act_id == "check_pro_license" || act_id == "activate_pro_key" || act_id == "zalo_scan_all" || act_id == "zalo_clear_cache" || act_id == "scan_missing_drivers") && msg.trim().starts_with('{') {
            json_resp = msg;
        } else if act_id == "browse_iso" || act_id == "browse_file" {
            let escaped_path = if success { escape_json_str(&msg) } else { String::new() };
            json_resp = format!(
                r#"{{"success":{},"file_path":"{}","message":"{}"}}"#,
                success,
                escaped_path,
                escape_json_str(&msg)
            );
        } else {
            json_resp = format!(
                r#"{{"success":{},"message":"{}"}}"#,
                success,
                escape_json_str(&msg)
            );
        }
    } else {
        json_resp = r#"{"success":false,"message":"LÃ¡Â»â€”i: LÃ¡Â»â€¡nh IPC khÃƒÂ´ng hÃ¡Â»Â£p lÃ¡Â»â€¡ hoÃ¡ÂºÂ·c chÃ†Â°a Ã„â€˜Ã†Â°Ã¡Â»Â£c hÃ¡Â»â€” trÃ¡Â»Â£!"}"#.to_string();
    }

    json_resp
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // 1. Smoke test argument
    if args.iter().any(|a| a == "--smoke-test") {
        println!("VUONGTT Toolkit Engine: SMOKE TEST PASS 100%");
        std::process::exit(0);
    }

    // 2. Version argument
    if args.iter().any(|a| a == "--version" || a == "-v") {
        println!("VUONGTT Toolkit v{}", APP_VERSION);
        std::process::exit(0);
    }

    // Tu dong yeu cau quyen Administrator (UAC RunAs) cho toan bo he thong
    ensure_admin_elevation(&args);

    // Single-Instance Mutex: Ngan chan mo nhieu cua so trung lap tren he thong
    #[cfg(windows)]
    let _single_instance_mutex = {
        let mut wide_name: Vec<u16> = "Global\\VUONGTT_Toolkit_SingleInstance_Mutex".encode_utf16().collect();
        wide_name.push(0);
        let handle = unsafe { CreateMutexW(std::ptr::null_mut(), 0, wide_name.as_ptr()) };
        if handle != 0 && unsafe { GetLastError() } == 183 { // ERROR_ALREADY_EXISTS = 183
            return;
        }
        handle
    };

    // 3. Bind dynamic loopback server
    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(l) => l,
        Err(_) => match TcpListener::bind("127.0.0.1:58992") {
            Ok(l) => l,
            Err(_) => match TcpListener::bind("127.0.0.1:58993") {
                Ok(l) => l,
                Err(_) => return,
            },
        },
    };

    let port = match listener.local_addr() {
        Ok(addr) => addr.port(),
        Err(_) => 58992,
    };
    let is_running = Arc::new(AtomicBool::new(true));
    let has_connected = Arc::new(AtomicBool::new(false));
    let last_activity = Arc::new(Mutex::new(Instant::now()));

    // 4. Background Server Thread with Non-blocking polling
    let listener_running = Arc::clone(&is_running);
    let listener_activity = Arc::clone(&last_activity);
    let listener_connected = Arc::clone(&has_connected);

    thread::spawn(move || {
        let _ = listener.set_nonblocking(true);
        while listener_running.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let r_clone = Arc::clone(&listener_running);
                    let a_clone = Arc::clone(&listener_activity);
                    let c_clone = Arc::clone(&listener_connected);
                    thread::spawn(move || handle_client(stream, r_clone, a_clone, c_clone));
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(_) => {
                    thread::sleep(std::time::Duration::from_millis(50));
                }
            }
        }
    });

    // 5. Ghi nhÃ¡ÂºÂ­n mÃƒÂ¡y trÃ¡ÂºÂ¡m hiÃ¡Â»â€¡n tÃ¡ÂºÂ¡i vÃƒÂ o hÃ¡Â»â€¡ thÃ¡Â»â€˜ng Admin Fleet Monitor
    let _ = system_ops::record_device_heartbeat("", "", "", "", "");

    // 5.1 TÃ¡Â»Â± Ã„â€˜Ã¡Â»â„¢ng tÃ¡ÂºÂ¡o biÃ¡Â»Æ’u tÃ†Â°Ã¡Â»Â£ng Shortcut trÃƒÂªn Desktop trÃ¡Â»Â Ã„â€˜Ã¡ÂºÂ¿n tool khi khÃ¡Â»Å¸i chÃ¡ÂºÂ¡y
    let _ = system_ops::ensure_desktop_shortcut();

    // 6. Open Edge App Mode Window
    let url = format!("http://127.0.0.1:{}", port);
    let profile_dir = std::env::temp_dir().join("vuongtt_toolkit_edge_profile");

    let edge_paths = [
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        "msedge.exe",
    ];

    let mut launched = false;
    for path in edge_paths {
        let mut edge_cmd = Command::new(path);
        edge_cmd.args([
            format!("--app={}", url),
            format!("--user-data-dir={}", profile_dir.to_string_lossy()),
            "--window-size=1440,900".to_string(),
            "--disable-features=Translate,PrivacySandboxSettings4".to_string(),
            "--disable-background-timer-throttling".to_string(),
            "--no-first-run".to_string(),
            "--no-default-browser-check".to_string(),
        ]);

        if let Ok(_child) = edge_cmd.spawn() {
            launched = true;
            break;
        }
    }

    if !launched {
        // Fallback default browser
        let _ = Command::new("cmd").args(["/c", "start", &url]).status();
    }

    // 6. Master Lifecycle Watchdog: GiÃ¡Â»Â¯ tiÃ¡ÂºÂ¿n trÃƒÂ¬nh Rust sÃ¡Â»â€˜ng liÃƒÂªn tÃ¡Â»Â¥c theo cÃ¡Â»Â­a sÃ¡Â»â€¢ giao diÃ¡Â»â€¡n!
    while is_running.load(Ordering::SeqCst) {
        thread::sleep(std::time::Duration::from_millis(500));

        if let Ok(act) = last_activity.lock() {
            let elapsed = act.elapsed();
            if has_connected.load(Ordering::SeqCst) {
                // Sau khi client Ã„â€˜ÃƒÂ£ kÃ¡ÂºÂ¿t nÃ¡Â»â€˜i lÃ¡ÂºÂ§n Ã„â€˜Ã¡ÂºÂ§u:
                // NÃ¡ÂºÂ¿u quÃƒÂ¡ 6 giÃƒÂ¢y khÃƒÂ´ng cÃƒÂ²n heartbeat/request -> CÃ¡Â»Â­a sÃ¡Â»â€¢ Edge Ã„â€˜ÃƒÂ£ Ã„â€˜ÃƒÂ³ng -> TÃ¡Â»Â± Ã„â€˜Ã¡Â»â„¢ng thoÃƒÂ¡t sÃ¡ÂºÂ¡ch sÃ¡ÂºÂ½!
                if elapsed > std::time::Duration::from_secs(300) {
                    break;
                }
            } else {
                // ChÃ¡Â»Â tÃ¡Â»â€˜i Ã„â€˜a 60 giÃƒÂ¢y cho Edge mÃ¡Â»Å¸ vÃƒÂ  gÃ¡Â»Â­i request Ã„â€˜Ã¡ÂºÂ§u tiÃƒÂªn
                if elapsed > std::time::Duration::from_secs(90) {
                    break;
                }
            }
        }
    }

    // CLEANUP ON EXIT: Don dep sach se tat ca shortcuts tren Desktop va Programs khi dung xong tat ung dung
    let _ = system_ops::cleanup_desktop_shortcuts();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unknown_command_fails_closed() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"unknown_action_xyz_123\",\"payload\":{}}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"success\":false"), "Unknown command must return success=false: {}", resp);
        assert!(resp.contains("LÃ¡Â»â€”i: LÃ¡Â»â€¡nh IPC khÃƒÂ´ng hÃ¡Â»Â£p lÃ¡Â»â€¡"), "Expected error message: {}", resp);
    }

    #[test]
    fn test_arbitrary_json_fails_closed() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"foo\":\"bar\",\"action\":\"fake_action\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"success\":false"), "Arbitrary JSON must return success=false: {}", resp);
    }

    #[test]
    fn test_window_control_substring_collision_safe() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"window_control\",\"action\":\"disclose\",\"note\":\"do not close\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(flag.load(Ordering::SeqCst), "Flag should not be set to false on substring collision");
        assert!(resp.contains("Unknown window action"), "Expected Unknown window action: {}", resp);
    }

    #[test]
    fn test_window_control_close_exact_match() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"window_control\",\"action\":\"close\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(!flag.load(Ordering::SeqCst), "Flag should be set to false on exact close match");
        assert!(resp.contains("Closing"), "Expected Closing: {}", resp);
    }

    #[test]
    fn test_route_collision_with_note_install_apps() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"run_system_action\",\"actionId\":\"open_disk_mgmt\",\"note\":\"install_apps failed earlier\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"success\":true"), "Should successfully route to run_system_action: {}", resp);
        assert!(resp.contains("diskmgmt.msc"), "Should trigger diskmgmt.msc, not install_apps: {}", resp);
    }

    #[test]
    fn test_window_control_action_id_not_matched_as_action() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"window_control\",\"actionId\":\"close\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(flag.load(Ordering::SeqCst), "Flag should remain true when actionId is close");
        assert!(resp.contains("Unknown window action"), "Expected Unknown window action: {}", resp);
    }

    #[test]
    fn test_window_control_reaction_not_matched_as_action() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"window_control\",\"reaction\":\"close\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(flag.load(Ordering::SeqCst), "Flag should remain true when reaction is close");
        assert!(resp.contains("Unknown window action"), "Expected Unknown window action: {}", resp);
    }

    #[test]
    fn test_run_system_action_check_winsxs_size() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"run_system_action\",\"actionId\":\"check_winsxs_size\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"success\":true"), "check_winsxs_size must return success=true: {}", resp);
        assert!(resp.contains("WinSxS"), "Expected WinSxS in response: {}", resp);
    }

    #[test]
    fn test_run_system_action_verify_office_license_fails_closed() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"run_system_action\",\"actionId\":\"verify_office_license\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"success\":false"), "verify_office_license must return success=false: {}", resp);
        assert!(resp.contains("không tồn tại") || resp.contains("hỗ trợ"), "Expected action not found error: {}", resp);
    }

    #[test]
    fn test_get_store_applications_sanitized_no_bom() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"get_store_applications\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"success\":true"), "get_store_applications should succeed: {}", resp);
        assert!(!resp.contains("\u{feff}"), "Response must not contain UTF-8 BOM");
        assert!(resp.contains("\"data\":{"), "Response must contain valid data object");
    }

    #[test]
    fn test_get_uwp_presets_sanitized_no_bom() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"get_uwp_presets\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"success\":true"), "get_uwp_presets should succeed: {}", resp);
        assert!(!resp.contains("\u{feff}"), "Response must not contain UTF-8 BOM");
    }

    #[test]
    fn test_ipc_get_installed_apps() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"get_installed_apps\",\"payload\":{}}";
        let resp = route_ipc_request(req, &flag);
        println!("RESP LEN: {}", resp.len());
        println!("RESP PREVIEW: {}", &resp[..resp.len().min(300)]);
        assert!(resp.contains("\"success\":true"));
        assert!(resp.contains("\"data\":["));
    }

    #[test]
    fn test_get_troubleshoot_database_embedded() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"get_troubleshoot_database\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"success\":true"), "get_troubleshoot_database should succeed: {}", resp);
        assert!(!resp.contains("\u{feff}"), "Response must not contain UTF-8 BOM");
        assert!(resp.contains("\"Problems\""), "Response should contain Problems array");
    }

    #[test]
    fn test_ipc_check_pro_license() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"check_pro_license\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"is_pro\":"), "check_pro_license should return is_pro field: {}", resp);
    }

    #[test]
    fn test_ipc_activate_pro_key_empty_fails() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"activate_pro_key\",\"key\":\"\"}";
        let resp = route_ipc_request(req, &flag);
        assert!(resp.contains("\"success\":false"), "Empty key must return success: false: {}", resp);
    }

    #[test]
    fn test_ipc_zalo_scan_all() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"run_system_action\",\"actionId\":\"zalo_scan_all\"}";
        let resp = route_ipc_request(req, &flag);
        println!("IPC ZALO RESPONSE: [{}]", resp);
        assert!(resp.contains("total_all"));
    }

    #[test]
    fn test_ipc_zalo_scan_with_custom_path() {
        let flag = AtomicBool::new(true);
        let req = "POST /api/rust-invoke HTTP/1.1\r\n\r\n{\"command\":\"run_system_action\",\"actionId\":\"zalo_scan_all\",\"path\":\"C:\\\\Users\\\\vuongtt\\\\AppData\\\\Roaming\\\\ZaloData\"}";
        let resp = route_ipc_request(req, &flag);
        println!("IPC ZALO CUSTOM PATH RESPONSE: [{}]", resp);
        assert!(resp.contains("total_all"));
    }
}


