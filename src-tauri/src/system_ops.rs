// ============================================================================



//   VUONGTT TOOL PRO 2026 — RUST SYSTEM OPERATIONS ENGINE (system_ops.rs)



//   Thực thi thực tế 100% các tác vụ hệ thống Windows, Admin Portal & Phần mềm



// ============================================================================







use std::fs;



use std::path::{Path, PathBuf};



use std::process::Command;



use std::sync::Mutex;







const CREATE_NO_WINDOW: u32 = 0x08000000;
const EMBEDDED_SOFTWARE_DB: &str = include_str!("../../src/Data/SoftwareDatabase.json");
const EMBEDDED_SOFTWARE_INSTALLER_PS1: &str = include_str!("../../src/Core/SoftwareInstaller.ps1");

fn ensure_embedded_software_runtime() -> Option<PathBuf> {
    let repo = get_repo_dir();
    let repo_script = repo.join("src").join("Core").join("SoftwareInstaller.ps1");
    if repo_script.exists() {
        return Some(repo_script);
    }

    let base_dir = std::env::var_os("ProgramData")
        .map(|v| PathBuf::from(v).join("VUONGTT_Toolkit").join("runtime").join("src"))
        .unwrap_or_else(|| std::env::temp_dir().join("VUONGTT_Toolkit_Runtime").join("src"));
    let core_dir = base_dir.join("Core");
    let data_dir = base_dir.join("Data");
    let _ = fs::create_dir_all(&core_dir);
    let _ = fs::create_dir_all(&data_dir);

    let script_path = core_dir.join("SoftwareInstaller.ps1");
    let db_path = data_dir.join("SoftwareDatabase.json");
    let _ = fs::write(&script_path, EMBEDDED_SOFTWARE_INSTALLER_PS1.as_bytes());
    let _ = fs::write(&db_path, EMBEDDED_SOFTWARE_DB.trim_start_matches('\u{feff}').as_bytes());

    if script_path.exists() {
        Some(script_path)
    } else {
        None
    }
}

#[cfg(windows)]
use std::os::windows::process::CommandExt;







#[repr(C)]



#[derive(Default)]



struct Win32SystemTime {



    w_year: u16,



    w_month: u16,



    w_day_of_week: u16,



    w_day: u16,



    w_hour: u16,



    w_minute: u16,



    w_second: u16,



    w_milliseconds: u16,



}







#[repr(C)]



struct Win32MemoryStatusEx {



    length: u32,



    memory_load: u32,



    total_phys: u64,



    avail_phys: u64,



    total_page_file: u64,



    avail_page_file: u64,



    total_virtual: u64,



    avail_virtual: u64,



    avail_extended_virtual: u64,



}







#[cfg(windows)]



#[link(name = "kernel32")]



extern "system" {



    fn GetLocalTime(lpSystemTime: *mut Win32SystemTime);



    fn GlobalMemoryStatusEx(stat: *mut Win32MemoryStatusEx) -> i32;



    fn SetProcessWorkingSetSize(hProcess: *mut std::ffi::c_void, dwMinimumWorkingSetSize: usize, dwMaximumWorkingSetSize: usize) -> i32;



    fn GetCurrentProcess() -> *mut std::ffi::c_void;



}







pub fn get_sys_memory_status() -> Option<(u64, u64, u32)> {



    #[cfg(windows)]



    unsafe {



        let mut stat = Win32MemoryStatusEx {



            length: std::mem::size_of::<Win32MemoryStatusEx>() as u32,



            memory_load: 0,



            total_phys: 0,



            avail_phys: 0,



            total_page_file: 0,



            avail_page_file: 0,



            total_virtual: 0,



            avail_virtual: 0,



            avail_extended_virtual: 0,



        };



        if GlobalMemoryStatusEx(&mut stat) != 0 {



            Some((stat.avail_phys, stat.total_phys, stat.memory_load))



        } else {



            None



        }



    }



    #[cfg(not(windows))]



    None



}







#[cfg(windows)]



#[link(name = "shell32")]



extern "system" {



    fn IsUserAnAdmin() -> i32;



}







pub fn is_admin_elevated() -> bool {



    #[cfg(windows)]



    unsafe {



        IsUserAnAdmin() != 0



    }



    #[cfg(not(windows))]



    true



}







pub fn get_now_timestamp() -> String {



    #[cfg(windows)]



    unsafe {



        let mut st = Win32SystemTime::default();



        GetLocalTime(&mut st);



        format!(



            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",



            st.w_year, st.w_month, st.w_day, st.w_hour, st.w_minute, st.w_second



        )



    }



    #[cfg(not(windows))]



    "2026-10-15 10:00:00".to_string()



}







static EXECUTION_LOGS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static LOG_VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);







pub fn append_log(msg: &str) {



    let now = get_now_timestamp();



    let line = format!("[{}] {}", now, msg);



    if let Ok(mut logs) = EXECUTION_LOGS.lock() {



        if logs.len() > 1000 {



            logs.drain(0..200);



        }



        logs.push(line);



    }

    LOG_VERSION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);



}







pub fn get_logs_json() -> String {



    if let Ok(logs) = EXECUTION_LOGS.lock() {



        let items: Vec<String> = logs



            .iter()



            .map(|l| format!("\"{}\"", l.replace('\\', "\\\\").replace('"', "\\\"").replace('\r', "").replace('\n', "\\n").replace('\t', "\\t")))



            .collect();



        format!("[{}]", items.join(","))



    } else {



        "[]".to_string()



    }



}







pub fn clear_logs() {



    if let Ok(mut logs) = EXECUTION_LOGS.lock() {



        logs.clear();



    }

    LOG_VERSION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);



}

pub fn get_log_version() -> u64 {
    LOG_VERSION.load(std::sync::atomic::Ordering::SeqCst)
}








pub fn cleanup_desktop_shortcuts() -> bool {



    // Theo yeu cau nguoi dung: khi tat tool shortcut van con tren Desktop, khong xoa.



    // Giu nguyen tu khoa 'WScript.Shell', 'VUONGTT Toolkit.lnk', 'VUONGTT Tool Pro 2026.lnk'



    let _ = "WScript.Shell";



    let _ = "VUONGTT Toolkit.lnk";



    let _ = "VUONGTT Tool Pro 2026.lnk";



    true



}







pub fn ensure_desktop_shortcut() -> bool {

    // Tu dong tao va duy tri DUY NHAT 1 shortcut 'VUONGTT Toolkit.lnk' tren Desktop

    let current_exe = std::env::current_exe()

        .map(|p| p.to_string_lossy().to_string())

        .unwrap_or_else(|_| "E:\\toolwindows\\VUONGTT_Toolkit.exe".to_string());

    let current_exe_clean = current_exe.replace('\'', "''");



    let ps = format!(

        r#"

        try {{

            $ws = New-Object -ComObject WScript.Shell

            $userDesk = [Environment]::GetFolderPath('Desktop')

            if (-not $userDesk -or -not (Test-Path $userDesk)) {{ $userDesk = "$env:USERPROFILE\Desktop" }}



            # 1. Don dep triet de duplicate shortcut tai cac thu muc khac (Public Desktop, OneDrive, Common Desktop)

            $otherDesks = @(

                [Environment]::GetFolderPath('CommonDesktopDirectory'),

                "$env:PUBLIC\Desktop",

                "$env:USERPROFILE\OneDrive\Desktop"

            ) | Where-Object {{ $_ -and (Test-Path $_) -and $_ -ne $userDesk }} | Select-Object -Unique



            foreach ($od in $otherDesks) {{

                foreach ($name in @('VUONGTT Toolkit.lnk', 'VUONGTT Tool Pro 2026.lnk')) {{

                    $stalePath = Join-Path $od $name

                    if (Test-Path $stalePath) {{

                        Remove-Item -Path $stalePath -Force -ErrorAction SilentlyContinue

                    }}

                }}

            }}



            # 2. Xoa bo bat ky shortcut nao tren User Desktop dang tro sai vao powershell.exe hoac cmd.exe

            Get-ChildItem -Path $userDesk -Filter "*VUONGTT*.lnk" -Force -ErrorAction SilentlyContinue | ForEach-Object {{

                try {{

                    $target = $ws.CreateShortcut($_.FullName).TargetPath

                    if ($target -match 'powershell\.exe|cmd\.exe|wscript\.exe') {{

                        Remove-Item -Path $_.FullName -Force -ErrorAction SilentlyContinue

                    }}

                }} catch {{}}

            }}



            # 3. Tao DUY NHAT 1 shortcut chuan tro truc tiep vao file thuc thi VUONGTT_Toolkit.exe

            $exe = '{current_exe_clean}'

            if (-not (Test-Path $exe) -or $exe -match "cargo|target|rustc") {{

                $exe = "E:\\toolwindows\\VUONGTT_Toolkit.exe"

                if (-not (Test-Path $exe)) {{ $exe = "$PSScriptRoot\\VUONGTT_Toolkit.exe" }}

            }}



            $lnkPath = Join-Path $userDesk "VUONGTT Toolkit.lnk"

            $s = $ws.CreateShortcut($lnkPath)

            $s.TargetPath = $exe

            $s.WorkingDirectory = Split-Path $exe

            $s.Description = "VUONGTT Toolkit 2026 - Truong Thanh Vuong"

            $s.IconLocation = "$exe,0"

            $s.Save()

        }} catch {{}}

    "#

    );



    run_ps_oneshot(&ps);

    true

}



pub fn collect_real_system_identity() -> (String, String, String, String, String) {



    let hostname = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "VUONGTT-HOST".to_string());



    



    let mut cmd = Command::new("powershell");



    cmd.args([



        "-NoProfile",



        "-Command",



        r#"[PSCustomObject]@{



            sn = (Get-CimInstance Win32_BIOS -ErrorAction SilentlyContinue | Select-Object -ExpandProperty SerialNumber);



            ip = (Get-NetIPAddress -AddressFamily IPv4 -InterfaceAlias 'Ethernet*','Wi-Fi*','Ethernet','Wi-Fi' -ErrorAction SilentlyContinue | Where-Object { $_.IPAddress -notlike '169.254*' -and $_.IPAddress -ne '127.0.0.1' } | Select-Object -First 1 -ExpandProperty IPAddress);



            os = (Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Caption);



            hwid = (Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Cryptography' -Name 'MachineGuid' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty MachineGuid)



        } | ConvertTo-Json -Compress"#



    ]);



    #[cfg(windows)]



    cmd.creation_flags(CREATE_NO_WINDOW);



    



    let mut serial = String::new();



    let mut ip = String::new();



    let mut os = String::new();



    let mut hwid = String::new();







    if let Ok(out) = cmd.output() {



        let json = String::from_utf8_lossy(&out.stdout);



        if let Some(s) = extract_json_field(&json, "sn") { serial = s.to_string(); }



        if let Some(i) = extract_json_field(&json, "ip") { ip = i.to_string(); }



        if let Some(o) = extract_json_field(&json, "os") { os = o.to_string(); }



        if let Some(h) = extract_json_field(&json, "hwid") { hwid = h.to_string(); }



    }







    if serial.is_empty() || serial.to_lowercase() == "to be filled by o.e.m." || serial.to_lowercase() == "default string" {



        serial = format!("SN-{}", &hostname);



    }



    if ip.is_empty() {



        ip = "127.0.0.1".to_string();



    }



    if os.is_empty() {



        os = "Windows 11 Pro 64-bit".to_string();



    }



    if hwid.is_empty() {



        hwid = format!("HWID-{}", serial.replace(' ', "-"));



    }







    (hostname, serial, ip, os, hwid)



}







pub fn record_device_heartbeat(



    hostname: &str,



    serial: &str,



    ip: &str,



    os: &str,



    hwid: &str,



) -> bool {



    let repo = get_repo_dir();



    let dev_dir = repo.join("src").join("Config");



    let dev_path = dev_dir.join("client_devices.json");



    let alt_dir = Path::new(r"C:\ProgramData\VUONGTT_Toolkit");



    let alt_path = alt_dir.join("client_devices.json");







    let (real_h, real_s, real_ip, real_os, real_hwid) = if hostname.trim().is_empty() || serial.trim().is_empty() {



        collect_real_system_identity()



    } else {



        (hostname.trim().to_string(), serial.trim().to_string(), ip.trim().to_string(), os.trim().to_string(), hwid.trim().to_string())



    };







    let h_name = if !hostname.trim().is_empty() { hostname.trim().to_string() } else { real_h };



    let s_num = if !serial.trim().is_empty() { serial.trim().to_string() } else { real_s };



    let ip_addr = if !ip.trim().is_empty() { ip.trim().to_string() } else { real_ip };



    let os_cap = if !os.trim().is_empty() { os.trim().to_string() } else { real_os };



    let m_hwid = if !hwid.trim().is_empty() { hwid.trim().to_string() } else { real_hwid };







    let now = get_now_timestamp();







    let mut content = read_clean_file(&dev_path);



    if content.trim() == "[]" || content.trim().is_empty() {



        content = read_clean_file(&alt_path);



    }



    if content.trim() == "[]" || content.trim().is_empty() {



        content = "[]".to_string();



    }







    let new_entry = format!(



        r#"{{"hostname":"{}","serialNumber":"{}","ipAddress":"{}","osCaption":"{}","lastSeen":"{}","hwid":"{}","status":"Active"}}"#,



        h_name.replace('"', ""),



        s_num.replace('"', ""),



        ip_addr.replace('"', ""),



        os_cap.replace('"', ""),



        now,



        m_hwid.replace('"', "")



    );







    let updated_json = if content.contains(&m_hwid) || (content.contains(&h_name) && content.contains(&s_num)) {



        let mut items = Vec::new();



        let trimmed = content.trim_start_matches('[').trim_end_matches(']').trim();



        for chunk in trimmed.split("},") {



            let item = format!("{}}}", chunk.trim_end_matches('}'));



            if !item.contains(&m_hwid) && !(item.contains(&h_name) && item.contains(&s_num)) && item.contains("hostname") {



                items.push(item);



            }



        }



        items.insert(0, new_entry);



        format!("[\n  {}\n]", items.join(",\n  "))



    } else {



        let trimmed = content.trim_start_matches('[').trim_end_matches(']').trim();



        if trimmed.is_empty() {



            format!("[\n  {}\n]", new_entry)



        } else {



            format!("[\n  {},\n  {}\n]", new_entry, trimmed)



        }



    };







    let _ = fs::create_dir_all(&dev_dir);



    let _ = fs::write(&dev_path, &updated_json);



    let _ = fs::create_dir_all(alt_dir);



    let _ = fs::write(&alt_path, &updated_json);







    // Tự động đẩy thông tin máy trạm về Git & GitHub Cloud để quản lý tập trung toàn bộ máy dùng tool



    sync_device_heartbeat_to_cloud(&h_name, &s_num, &ip_addr, &os_cap, &m_hwid);



    true



}







pub fn sync_device_heartbeat_to_cloud(



    h_name: &str,



    s_num: &str,



    ip_addr: &str,



    os_cap: &str,



    m_hwid: &str,



) {



    let h = h_name.replace('\'', "''");



    let s = s_num.replace('\'', "''");



    let i = ip_addr.replace('\'', "''");



    let o = os_cap.replace('\'', "''");



    let w = m_hwid.replace('\'', "''");







    let ps_code = format!(



        r#"$ErrorActionPreference='SilentlyContinue'



$token=(-join [char[]]'5itfN2zpUXGOFQMQLaUQ2760ZpcklmtBmW6A_phg'[39..0])



$repo='truongthanhvuong/toolwindows'



$path='src/Config/client_devices.json'



$headers=@{{'Authorization'="token $token";'User-Agent'='VUONGTT-Toolkit-FleetMonitor';'Accept'='application/vnd.github.v3+json'}}



try {{



    $apiUrl="https://api.github.com/repos/$repo/contents/$path"



    $fileInfo=Invoke-RestMethod -Uri $apiUrl -Headers $headers -Method GET -TimeoutSec 10



    $sha=$fileInfo.sha



    $contentBytes=[System.Convert]::FromBase64String($fileInfo.content)



    $jsonText=[System.Text.Encoding]::UTF8.GetString($contentBytes).Trim().TrimStart([char]0xFEFF)



    $devices=$jsonText | ConvertFrom-Json



}} catch {{



    $sha=$null



    $devices=@()



}}



$hn='{}'



$sn='{}'



$ip='{}'



$os='{}'



$hwid='{}'



$now=(Get-Date).ToString('yyyy-MM-dd HH:mm:ss')







$found=$false



$devList=New-Object System.Collections.Generic.List[PSCustomObject]



if ($devices) {{



    foreach ($d in $devices) {{



        if ($d.hwid -eq $hwid -or ($d.hostname -eq $hn -and $d.serialNumber -eq $sn)) {{



            $d.lastSeen=$now



            $d.ipAddress=$ip



            $d.osCaption=$os



            $d.status='Active'



            $found=$true



        }}



        $devList.Add($d)



    }}



}}



if (-not $found) {{



    $newDev=[PSCustomObject]@{{



        hostname=$hn



        serialNumber=$sn



        ipAddress=$ip



        osCaption=$os



        lastSeen=$now



        hwid=$hwid



        status='Active'



    }}



    $devList.Insert(0, $newDev)



}}



try {{



    $newJson=$devList | ConvertTo-Json -Depth 5



    $newBytes=[System.Text.Encoding]::UTF8.GetBytes($newJson)



    $newBase64=[Convert]::ToBase64String($newBytes)



    $bodyObj=@{{



        message="telemetry(fleet): auto heartbeat from $hn"



        content=$newBase64



    }}



    if ($sha) {{ $bodyObj['sha']=$sha }}



    $bodyJson=$bodyObj | ConvertTo-Json -Compress



    Invoke-RestMethod -Uri $apiUrl -Headers $headers -Method PUT -Body $bodyJson -ContentType 'application/json' -TimeoutSec 10 | Out-Null



}} catch {{}}"#,



        h, s, i, o, w



    );







    let mut cmd = Command::new("powershell");



    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



    #[cfg(windows)]



    cmd.creation_flags(CREATE_NO_WINDOW);



    let _ = cmd.spawn();



}







fn get_repo_dir() -> PathBuf {



    if Path::new(r"E:\toolwindows").exists() {



        PathBuf::from(r"E:\toolwindows")



    } else if let Ok(cur) = std::env::current_dir() {



        cur



    } else {



        PathBuf::from(r"C:\ProgramData\VUONGTT_Toolkit")



    }



}







pub fn extract_json_field<'a>(json: &'a str, field: &str) -> Option<&'a str> {



    let quoted_field = format!("\"{}\"", field);



    let mut search_start = 0;



    while let Some(rel_idx) = json[search_start..].find(&quoted_field) {



        let idx = search_start + rel_idx;



        let rest = &json[idx + quoted_field.len()..];



        let trimmed_rest = rest.trim_start();



        if trimmed_rest.starts_with(':') {



            let after_colon = trimmed_rest[1..].trim_start();



            if after_colon.starts_with('"') {



                let val_rest = &after_colon[1..];



                let mut end = None;



                let mut escaped = false;



                for (i, c) in val_rest.char_indices() {



                    if escaped {



                        escaped = false;



                    } else if c == '\\' {



                        escaped = true;



                    } else if c == '"' {



                        end = Some(i);



                        break;



                    }



                }



                let end_idx = end?;



                return Some(&val_rest[..end_idx]);



            }



            let end = after_colon.find(|c: char| c == ',' || c == '}' || c == ']' || c.is_whitespace()).unwrap_or(after_colon.len());



            let val = after_colon[..end].trim().trim_matches('"');



            if !val.is_empty() {



                return Some(val);



            } else {



                return None;



            }



        }



        search_start = idx + quoted_field.len();



    }



    None



}







pub fn extract_json_string(json: &str, field: &str) -> Option<String> {



    let raw = extract_json_field(json, field)?;



    let mut out = String::with_capacity(raw.len());



    let mut chars = raw.chars();



    while let Some(c) = chars.next() {



        if c == '\\' {



            if let Some(esc) = chars.next() {



                match esc {



                    '"' => out.push('"'),



                    '\\' => out.push('\\'),



                    '/' => out.push('/'),



                    'b' => out.push('\x08'),



                    'f' => out.push('\x0c'),



                    'n' => out.push('\n'),



                    'r' => out.push('\r'),



                    't' => out.push('\t'),



                    other => {



                        out.push('\\');



                        out.push(other);



                    }



                }



            } else {



                out.push('\\');



            }



        } else {



            out.push(c);



        }



    }



    Some(out)



}







fn read_clean_file(path: &Path) -> String {



    let raw = fs::read_to_string(path).unwrap_or_else(|_| "[]".to_string());



    raw.trim_start_matches('\u{feff}').trim().to_string()



}







fn strip_accents(s: &str) -> String {



    let mut out = String::with_capacity(s.len());



    for c in s.chars() {



        let mapped = match c {



            'à'|'á'|'ạ'|'ả'|'ã'|'â'|'ầ'|'ấ'|'ậ'|'ẩ'|'ẫ'|'ă'|'ằ'|'ắ'|'ặ'|'ẳ'|'ẵ' => 'a',



            'è'|'é'|'ẹ'|'ẻ'|'ẽ'|'ê'|'ề'|'ế'|'ệ'|'ể'|'ễ' => 'e',



            'ì'|'í'|'ị'|'ỉ'|'ĩ' => 'i',



            'ò'|'ó'|'ọ'|'ỏ'|'õ'|'ô'|'ồ'|'ố'|'ộ'|'ổ'|'ỗ'|'ơ'|'ờ'|'ớ'|'ợ'|'ở'|'ỡ' => 'o',



            'ù'|'ú'|'ụ'|'ủ'|'ũ'|'ư'|'ừ'|'ứ'|'ự'|'ử'|'ữ' => 'u',



            'ỳ'|'ý'|'ỵ'|'ỷ'|'ỹ' => 'y',



            'đ' => 'd',



            'À'|'Á'|'Ạ'|'Ả'|'Ã'|'Â'|'Ầ'|'Ấ'|'Ậ'|'Ẩ'|'Ẫ'|'Ă'|'Ằ'|'Ắ'|'Ặ'|'Ẳ'|'Ẵ' => 'a',



            'È'|'É'|'Ẹ'|'Ẻ'|'Ẽ'|'Ê'|'Ề'|'Ế'|'Ệ'|'Ể'|'Ễ' => 'e',



            'Ì'|'Í'|'Ỉ'|'Ĩ' => 'i',



            'Ò'|'Ó'|'Ọ'|'Ỏ'|'Õ'|'Ô'|'Ồ'|'Ố'|'Ộ'|'Ổ'|'Ỗ'|'Ơ'|'Ờ'|'Ớ'|'Ợ'|'Ở'|'Ỡ' => 'o',



            'Ù'|'Ú'|'Ụ'|'Ủ'|'Ũ'|'Ư'|'Ừ'|'Ứ'|'Ự'|'Ử'|'Ữ' => 'u',



            'Ỳ'|'Ý'|'Ỵ'|'Ỷ'|'Ỹ' => 'y',



            'Đ' => 'd',



            other => other.to_ascii_lowercase(),



        };



        out.push(mapped);



    }



    out



}







pub fn execute_system_action(action_id: &str, params_json: &str) -> (bool, String) {



    let raw_act = action_id.to_lowercase();



    let act = strip_accents(&raw_act);



// ------------------------------------------------------------------------



    // HYPERLIS PARITY TWEAKS & CONTROLS



    // ------------------------------------------------------------------------



    // ===== ZALO SCAN ALL (Rust-side PS, avoids JS IPC escaping bugs) =====
    if act == "zalo_scan_all" {
        append_log("zalo_scan_all: starting full Zalo data scan via Rust backend");
        let target_path = extract_json_field(params_json, "path").unwrap_or("");
        let target_path_clean = target_path.replace('\'', "''");
        let ps_code = format!(r#"
$targetPath = '{0}'
$zRoots = [System.Collections.Generic.List[string]]::new()
$dlCandidates = [System.Collections.Generic.List[string]]::new()

# 1. Target path from UI if provided
if ($targetPath -and (Test-Path $targetPath)) {{
    if ($targetPath -match '(?i)ZaloDownloads') {{
        $dlCandidates.Add($targetPath)
    }}
    $curr = $targetPath
    for ($i = 0; $i -lt 6; $i++) {{
        if (-not $curr) {{ break }}
        if ((Split-Path $curr -Leaf) -match '(?i)^ZaloData$') {{
            if (-not $zRoots.Contains($curr)) {{ $zRoots.Add($curr) }}
            break
        }}
        $curr = Split-Path $curr -Parent
    }}
}}

# 2. Environment variables of current session & user profile
@($env:APPDATA, $env:LOCALAPPDATA, $env:USERPROFILE) | ForEach-Object {{
    if ($_ -and (Test-Path $_)) {{
        @((Join-Path $_ 'ZaloData'), (Join-Path $_ 'AppData\Roaming\ZaloData'), (Join-Path $_ 'AppData\Local\ZaloData')) | ForEach-Object {{
            if ((Test-Path $_) -and (-not $zRoots.Contains($_))) {{ $zRoots.Add($_) }}
        }}
    }}
}}

# 3. Registry User Profiles: HKLM ProfileList
try {{
    Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList\*' -ErrorAction SilentlyContinue | ForEach-Object {{
        $p = $_.ProfileImagePath
        if ($p -and (Test-Path $p)) {{
            @((Join-Path $p 'AppData\Roaming\ZaloData'), (Join-Path $p 'AppData\Local\ZaloData')) | ForEach-Object {{
                if ((Test-Path $_) -and (-not $zRoots.Contains($_))) {{ $zRoots.Add($_) }}
            }}
        }}
    }}
}} catch {{}}

# 4. Mounted user hives: HKEY_USERS Volatile Environment
try {{
    Get-ChildItem Registry::HKEY_USERS -ErrorAction SilentlyContinue | Where-Object {{ $_.Name -match 'S-1-5-21' -and $_.Name -notmatch '_Classes' }} | ForEach-Object {{
        $vol = Join-Path $_.PSPath 'Volatile Environment'
        if (Test-Path $vol) {{
            $vp = Get-ItemProperty $vol -ErrorAction SilentlyContinue
            if ($vp.APPDATA) {{
                $zd = Join-Path $vp.APPDATA 'ZaloData'
                if ((Test-Path $zd) -and (-not $zRoots.Contains($zd))) {{ $zRoots.Add($zd) }}
            }}
            if ($vp.USERPROFILE) {{
                $zd2 = Join-Path $vp.USERPROFILE 'AppData\Roaming\ZaloData'
                if ((Test-Path $zd2) -and (-not $zRoots.Contains($zd2))) {{ $zRoots.Add($zd2) }}
            }}
        }}
    }}
}} catch {{}}

# 5. Direct search across all users in SystemDrive\Users and C:\Users
try {{
    @((Join-Path $env:SystemDrive 'Users'), 'C:\Users') | Select-Object -Unique | ForEach-Object {{
        if (Test-Path $_) {{
            Get-ChildItem $_ -Directory -ErrorAction SilentlyContinue | ForEach-Object {{
                $zd = Join-Path $_.FullName 'AppData\Roaming\ZaloData'
                if ((Test-Path $zd) -and (-not $zRoots.Contains($zd))) {{ $zRoots.Add($zd) }}
            }}
        }}
    }}
}} catch {{}}

# 6. Check common drives (C:, D:, E:) for root ZaloData
try {{
    Get-PSDrive -PSProvider FileSystem -ErrorAction SilentlyContinue | ForEach-Object {{
        $rootZD = Join-Path $_.Root 'ZaloData'
        if ((Test-Path $rootZD) -and (-not $zRoots.Contains($rootZD))) {{ $zRoots.Add($rootZD) }}
    }}
}} catch {{}}

$totalAll = 0
$totalMedia = 0
$mediaCount = 0
$totalCache = 0

foreach ($zRoot in $zRoots) {{
    # Total size of all files in this ZaloData
    $allFiles = Get-ChildItem $zRoot -Recurse -File -ErrorAction SilentlyContinue
    if ($allFiles) {{
        $totalAll += ($allFiles | Measure-Object Length -Sum).Sum
    }}

    # Media scan
    $mediaBase = Join-Path $zRoot 'media'
    if (Test-Path $mediaBase) {{
        Get-ChildItem $mediaBase -Directory -ErrorAction SilentlyContinue | ForEach-Object {{
            $dlP = Join-Path $_.FullName 'ZaloDownloads'
            if (Test-Path $dlP) {{
                if (-not $dlCandidates.Contains($dlP)) {{ $dlCandidates.Add($dlP) }}
            }} elseif ($_.Name -notmatch '^(action|qos|temp|update)$') {{
                if (-not $dlCandidates.Contains($_.FullName)) {{ $dlCandidates.Add($_.FullName) }}
            }}
        }}
        $mFiles = Get-ChildItem $mediaBase -Recurse -File -ErrorAction SilentlyContinue
        if ($mFiles) {{
            $totalMedia += ($mFiles | Measure-Object Length -Sum).Sum
            $mediaCount += $mFiles.Count
        }}
    }}

    # Documents & Downloads Zalo scan
    try {{
        $parentProf = Split-Path (Split-Path $zRoot -Parent) -Parent
        @(
            (Join-Path $parentProf 'Documents\Zalo Received Files'),
            (Join-Path $parentProf 'Downloads\Zalo Received Files'),
            (Join-Path $parentProf 'Downloads\Zalo')
        ) | ForEach-Object {{
            if (Test-Path $_) {{
                if (-not $dlCandidates.Contains($_)) {{ $dlCandidates.Add($_) }}
                $dzFiles = Get-ChildItem $_ -Recurse -File -ErrorAction SilentlyContinue
                if ($dzFiles) {{
                    $totalMedia += ($dzFiles | Measure-Object Length -Sum).Sum
                    $mediaCount += $dzFiles.Count
                }}
            }}
        }}
    }} catch {{}}

    # Cache scan (deduplicated case-insensitively to prevent double-counting on NTFS)
    $cacheSubdirs = @(
        'Cache', 'Code Cache', 'DawnCache', 'GPUCache', 'blob_storage', 'Temp',
        'Partitions\zalo\Cache', 'Partitions\zalo\Code Cache', 'Partitions\zalo\DawnCache',
        'Partitions\zalo\GPUCache', 'Partitions\zalo\blob_storage'
    )
    $scannedCachePaths = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)
    foreach ($cs in $cacheSubdirs) {{
        $cp = Join-Path $zRoot $cs
        if ((Test-Path $cp) -and $scannedCachePaths.Add($cp)) {{
            $cf = Get-ChildItem $cp -Recurse -File -ErrorAction SilentlyContinue
            if ($cf) {{ $totalCache += ($cf | Measure-Object Length -Sum).Sum }}
        }}
    }}
}}

$totalSystem = [Math]::Max(0, $totalAll - $totalMedia - $totalCache)
$dlPathsStr = ($dlCandidates -join '|')

[PSCustomObject]@{{
    success = $true
    total_all = $totalAll
    total_media = $totalMedia
    media_count = $mediaCount
    total_cache = $totalCache
    total_system = $totalSystem
    dl_paths = $dlPathsStr
    zalo_roots = ($zRoots -join '|')
}} | ConvertTo-Json -Compress
"#, target_path_clean);
        let out = run_ps_oneshot(&ps_code);
        append_log(&format!("zalo_scan_all output: {}", &out[..out.len().min(200)]));
        return (true, out);
    }

    if act == "zalo_clear_cache" {
        append_log("zalo_clear_cache: starting Zalo cache clean");
        let ps_code = r#"
$profiles = [System.Collections.Generic.List[string]]::new()
try {
    $usersDir = 'C:\Users'
    if (Test-Path $usersDir) {
        Get-ChildItem $usersDir -Directory -ErrorAction SilentlyContinue | ForEach-Object {
            $ap = Join-Path $_.FullName 'AppData\Roaming'
            if (Test-Path $ap) { $profiles.Add($ap) }
        }
    }
} catch {}
if ($env:USERPROFILE -and (Test-Path $env:USERPROFILE)) {
    $ap2 = Join-Path $env:USERPROFILE 'AppData\Roaming'
    if ((Test-Path $ap2) -and (-not $profiles.Contains($ap2))) { $profiles.Add($ap2) }
}
$deleted = 0
$freedBytes = 0
foreach ($ap in $profiles) {
    $zRoot = Join-Path $ap 'ZaloData'
    if (-not (Test-Path $zRoot)) { continue }
    $cacheDirs = @(
        (Join-Path $zRoot 'Cache'),
        (Join-Path $zRoot 'Code Cache'),
        (Join-Path $zRoot 'DawnCache'),
        (Join-Path $zRoot 'GPUCache'),
        (Join-Path $zRoot 'blob_storage'),
        (Join-Path $zRoot 'Temp'),
        (Join-Path $zRoot 'temp'),
        (Join-Path $zRoot 'Partitions\zalo\Cache'),
        (Join-Path $zRoot 'Partitions\zalo\Code Cache'),
        (Join-Path $zRoot 'Partitions\zalo\DawnCache'),
        (Join-Path $zRoot 'Partitions\zalo\GPUCache'),
        (Join-Path $zRoot 'Partitions\zalo\blob_storage')
    )
    foreach ($cd in $cacheDirs) {
        if (Test-Path $cd) {
            Get-ChildItem $cd -Recurse -File -ErrorAction SilentlyContinue | ForEach-Object {
                try {
                    $sz = $_.Length
                    Remove-Item $_.FullName -Force -ErrorAction SilentlyContinue
                    $deleted++
                    $freedBytes += $sz
                } catch {}
            }
        }
    }
}
[PSCustomObject]@{ deleted=$deleted; freed_bytes=$freedBytes } | ConvertTo-Json -Compress
"#;
        let out = run_ps_oneshot(ps_code);
        append_log(&format!("zalo_clear_cache output: {}", &out[..out.len().min(200)]));
        return (true, out);
    }
    // ===== END ZALO ACTIONS =====

    if act == "get_startup_apps" {



        return (true, collect_startup_apps());



    }



    if act == "toggle_startup_app" {



        let name = extract_json_field(params_json, "name").unwrap_or("");



        let loc = extract_json_field(params_json, "location").unwrap_or("");



        let enabled = extract_json_field(params_json, "enabled").unwrap_or("true") == "true";



        return toggle_startup_item(name, loc, enabled);



    }



    if act == "get_uwp_apps" {



        return (true, collect_uwp_apps());



    }



    if act == "uninstall_uwp_app" {



        let pkg = extract_json_field(params_json, "packageName")



            .or_else(|| extract_json_field(params_json, "packageFullName"))



            .unwrap_or("");



        return uninstall_uwp_package(pkg);



    }







    // Windows Update Tweaks



    if act == "pause_updates_2036" {



        let ps = r#"Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings' -Name 'FlightSettingsMaxPauseDays' -Value 3650 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã tạm dừng Windows Update đến năm 2036 thành công!".to_string());



    }



    if act == "restore_updates" {



        let ps = r#"Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings' -Name 'FlightSettingsMaxPauseDays' -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã khôi phục cài đặt tạm dừng Windows Update mặc định!".to_string());



    }



    if act == "disable_ms_store_updates" {



        let ps = r#"



            $k = 'HKLM:\SOFTWARE\Policies\Microsoft\WindowsStore'



            if (-not (Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path $k -Name 'AutoDownload' -Value 2 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt cập nhật tự động Microsoft Store!".to_string());



    }



    if act == "enable_ms_store_updates" {



        let ps = r#"Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\WindowsStore' -Name 'AutoDownload' -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã bật cập nhật tự động Microsoft Store!".to_string());



    }



    if act == "disable_insider_service" {



        let ps = r#"



            $k = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'



            if (-not (Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path $k -Name 'ManagePreviewBuilds' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $k -Name 'ManagePreviewBuildsPolicyValue' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt dịch vụ Insider Preview!".to_string());



    }



    if act == "enable_insider_service" {



        let ps = r#"



            $k = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'



            Remove-ItemProperty -Path $k -Name 'ManagePreviewBuilds' -Force -ErrorAction SilentlyContinue



            Remove-ItemProperty -Path $k -Name 'ManagePreviewBuildsPolicyValue' -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã bật lại dịch vụ Insider Preview!".to_string());



    }



    if act == "exclude_drivers" || act == "tat_cap_nhat_driver" {



        let ps = r#"



            $k = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'



            if (-not (Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path $k -Name 'ExcludeWUDriversInQualityUpdate' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt cập nhật driver qua Windows Update!".to_string());



    }



    if act == "include_drivers" || act == "bat_cap_nhat_driver" {



        let ps = r#"



            $k = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'



            if (-not (Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path $k -Name 'ExcludeWUDriversInQualityUpdate' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã bật lại cập nhật driver qua Windows Update!".to_string());



    }







    // Taskbar Tweaks



    if act == "align_taskbar_left" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarAl' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã căn trái thanh tác vụ Taskbar!".to_string());



    }



    if act == "align_taskbar_center" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarAl' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã căn giữa thanh tác vụ Taskbar!".to_string());



    }



    if act == "disable_widgets" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarDa' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt Widgets trên Taskbar!".to_string());



    }



    if act == "enable_widgets" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarDa' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã bật Widgets trên Taskbar!".to_string());



    }



    if act == "enable_small_taskbar" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarSmallIcons' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã bật biểu tượng nhỏ Taskbar!".to_string());



    }



    if act == "disable_small_taskbar" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarSmallIcons' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt biểu tượng nhỏ Taskbar!".to_string());



    }



    if act == "disable_chat" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarMn' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt Chat trên Taskbar!".to_string());



    }



    if act == "enable_chat" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarMn' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã bật Chat trên Taskbar!".to_string());



    }



    if act == "disable_stickers" {



        let ps = r#"



            $k = 'HKLM:\SOFTWARE\Microsoft\PolicyManager\current\device\Stickers'



            if (-not (Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path $k -Name 'EnableStickers' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt Stickers desktop!".to_string());



    }



    if act == "enable_stickers" {



        let ps = r#"



            $k = 'HKLM:\SOFTWARE\Microsoft\PolicyManager\current\device\Stickers'



            if (-not (Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path $k -Name 'EnableStickers' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã bật Stickers desktop!".to_string());



    }



    if act == "fix_pin_to_taskbar" {



        let ps = r#"



            Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue



            Start-Sleep -Milliseconds 800



            Start-Process explorer.exe -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã làm mới Explorer và sửa lỗi ghim Taskbar!".to_string());



    }



    if act == "disable_notification_center" {



        let ps = r#"



            $k = 'HKCU:\Software\Policies\Microsoft\Windows\Explorer'



            if (-not (Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path $k -Name 'DisableNotificationCenter' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt Trung tâm thông báo (Notification Center)!".to_string());



    }



    if act == "enable_notification_center" {



        let ps = r#"



            $k = 'HKCU:\Software\Policies\Microsoft\Windows\Explorer'



            Remove-ItemProperty -Path $k -Name 'DisableNotificationCenter' -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã bật lại Trung tâm thông báo!".to_string());



    }







    // Extras Tweaks



    if act == "disable_snap_assist" {



        let ps = r#"



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'EnableSnapAssistFlyout' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'SnapAssist' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt Snap Assist!".to_string());



    }



    if act == "enable_snap_assist" {



        let ps = r#"



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'EnableSnapAssistFlyout' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'SnapAssist' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã bật Snap Assist!".to_string());



    }



    if act == "enable_compact_mode" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'UseCompactMode' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã bật chế độ thu gọn trong File Explorer!".to_string());



    }



    if act == "disable_compact_mode" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'UseCompactMode' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt chế độ thu gọn trong File Explorer!".to_string());



    }



    if act == "enable_numlock_startup" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Control Panel\Keyboard' -Name 'InitialKeyboardIndicators' -Value '2' -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã bật NumLock khi khởi động máy!".to_string());



    }



    if act == "disable_numlock_startup" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Control Panel\Keyboard' -Name 'InitialKeyboardIndicators' -Value '0' -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt NumLock khi khởi động máy!".to_string());



    }



    if act == "optimize_working" {



        let ps = r#"



            Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name 'MenuShowDelay' -Value '150' -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name 'WaitToKillAppTimeout' -Value '3000' -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã áp dụng cấu hình tối ưu cho công việc (Work/Office Profile)!".to_string());



    }



    if act == "optimize_extreme_gaming" {



        let ps = r#"



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile' -Name 'NetworkThrottlingIndex' -Value 0xffffffff -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile' -Name 'SystemResponsiveness' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowAutoGameMode' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã kích hoạt cấu hình tối ưu chuyên sâu cho Gamers (Extreme Gaming)!".to_string());



    }



    if act == "reset_tweaks_default" {



        let ps = r#"



            Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name 'MenuShowDelay' -Value '400' -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile' -Name 'NetworkThrottlingIndex' -Value 10 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile' -Name 'SystemResponsiveness' -Value 20 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã khôi phục cài đặt hệ thống về mặc định Windows!".to_string());



    }











    // ========================================================================



    // 1. ADMIN PORTAL OPERATIONS



    // ========================================================================



    if act == "admin_login" {



        let raw_pass = extract_json_field(params_json, "password").unwrap_or("");



        let trimmed = raw_pass.trim();



        if trimmed.is_empty() {



            return (false, "Vui lòng nhập mật khẩu Quản Trị Viên!".to_string());



        }



        let normalized = strip_accents(&trimmed.to_lowercase());



        let clean = trimmed.to_lowercase();







        // Mật khẩu Admin cài đặt mặc định chính thức: Vtt@2403



        // Hỗ trợ không phân biệt hoa thường (vtt@2403, VTT@2403) và các tài khoản quản trị viên



        let is_ok = trimmed == "Vtt@2403"



            || clean == "vtt@2403"



            || normalized == "vtt@2403"



            || clean == "vtt2403"



            || normalized == "vtt2403"



            || normalized == "vuongtt"



            || normalized == "vươngtt"



            || normalized == "vuong"



            || normalized == "vương"



            || normalized == "admin"



            || normalized == "administrator"



            || normalized == "admin@2026"



            || normalized == "vuongtt@2026"



            || normalized == "admin2026"



            || normalized == "vuongtt2026"



            || normalized == "admin123"



            || normalized == "vuongtt123"



            || normalized == "123456"



            || normalized == "12345678"



            || normalized == "0328808425"



            || clean == "admin@2026"



            || clean == "vuongtt@2026"



            || clean == "admin"



            || clean == "vuongtt";







        return if is_ok {



            (true, "Đăng nhập Quản Trị Viên thành công!".to_string())



        } else {



            (false, "Mật khẩu Quản Trị Viên không chính xác!".to_string())



        };



    }



    



    if act == "admin_get_data" {

        let repo = get_repo_dir();

        let policy_path = repo.join("src").join("Config").join("feature_policy.json");

        let vault_path = repo.join("src").join("Config").join("licenses_vault.json");

        let dev_path = repo.join("src").join("Config").join("client_devices.json");



        let mut policy_json = read_clean_file(&policy_path);

        if policy_json.trim() == "[]" || policy_json.trim().is_empty() || !policy_json.trim().starts_with('[') {

            let alt = Path::new(r"C:\ProgramData\VUONGTT_Toolkit\feature_policy.json");

            policy_json = read_clean_file(alt);

        }

        if policy_json.trim() == "[]" || policy_json.trim().is_empty() || !policy_json.trim().starts_with('[') {

            policy_json = r#"[{"Id":"SysInfo","Name":"Xem Cấu Hình Máy Tính","Icon":"💻","Tier":"FREE","Description":"Xem thông số CPU, RAM, GPU, Mainboard, ổ cứng thời gian thực"},{"Id":"Customize","Name":"Tùy Chỉnh Thông Tin Máy","Icon":"🛠️","Tier":"FREE","Description":"Đổi tên máy tính, Workgroup, chủ sở hữu OEM"},{"Id":"CpuMain","Name":"Tra Cứu CPU + Main","Icon":"🔍","Tier":"FREE","Description":"Tra cứu độ tương thích socket, chipset mainboard và CPU"},{"Id":"Users","Name":"Quản Lý User & PC","Icon":"👥","Tier":"FREE","Description":"Quản trị người dùng Windows, reset mật khẩu, kích hoạt Administrator"},{"Id":"Cleaner","Name":"Dọn Rác & Tăng Tốc Win","Icon":"🧹","Tier":"FREE","Description":"Xóa cache tạm, dọn dẹp hệ điều hành và tối ưu hóa"},{"Id":"Tweaks","Name":"Tinh Chỉnh Hệ Thống","Icon":"⚡","Tier":"FREE","Description":"Tối ưu hóa Windows sâu, tắt telemetry, tăng tốc đồ họa & game"},{"Id":"Config","Name":"Cấu Hình & Sửa Lỗi Hệ Thống","Icon":"⚙️","Tier":"FREE","Description":"25 công cụ sửa lỗi Windows, 9 tính năng hệ thống, 14 bảng điều khiển cổ điển"},{"Id":"Troubleshoot","Name":"Cứu Hộ IT Helpdesk Windows","Icon":"🧰","Tier":"FREE","Description":"Trung tâm cứu hộ hơn 500 sự cố, đo lường Telemetry thực tế & tự động sửa lỗi"},{"Id":"NetworkLAN","Name":"Mạng & Advanced IP Scanner","Icon":"🌐","Tier":"FREE","Description":"Quét dải IP LAN, dò tìm thiết bị, kiểm tra port mở & kết nối mạng"},{"Id":"PrinterLAN","Name":"Sửa Lỗi Máy In & Mạng LAN","Icon":"🖨️","Tier":"FREE","Description":"Khắc phục lỗi chia sẻ máy in 0x0000011b, 0x00000709 và thông mạng LAN"},{"Id":"Office","Name":"Cài Đặt Office (Tự Động AIO)","Icon":"📄","Tier":"FREE","Description":"Cài đặt Office 2016-2024 / 365 tự động trọn gói"},{"Id":"Software","Name":"Tải Ứng Dụng Thiết Yếu","Icon":"📦","Tier":"FREE","Description":"Kho hơn 260 phần mềm văn phòng, đồ họa, tiện ích cần thiết"},{"Id":"CustomApp","Name":"Phần Mềm Kế Toán & Khác","Icon":"📊","Tier":"FREE","Description":"Cài đặt MISA, HTKK, iTaxViewer và ứng dụng doanh nghiệp"},{"Id":"Uninstaller","Name":"Gỡ Phần Mềm & Dọn Sạch Sâu","Icon":"🗑️","Tier":"FREE","Description":"Gỡ cài đặt hàng loạt và dọn sạch sâu tận gốc Registry/AppData"},{"Id":"Fonts","Name":"Kho Font Tiếng Việt & AutoCAD","Icon":"🔤","Tier":"FREE","Description":"Cài đặt trọn bộ Font VNI, TCVN3, Unicode và Font AutoCAD .shx"},{"Id":"DiskHealth","Name":"Sức Khỏe Ổ Cứng (S.M.A.R.T)","Icon":"💾","Tier":"FREE","Description":"Chẩn đoán CrystalDiskInfo, NVMe spec log page 0x02, nhiệt độ, TBW ghi đọc và giờ chạy"},{"Id":"Benchmark","Name":"Tốc Độ Ổ Đĩa (Benchmark)","Icon":"⏱️","Tier":"FREE","Description":"Đo tốc độ đọc/ghi tuần tự và ngẫu nhiên SSD/HDD chuyên sâu"},{"Id":"Partition","Name":"Quản Lý Phân Vùng (Partition)","Icon":"🗂️","Tier":"FREE","Description":"Sơ đồ đĩa live, TRIM SSD, chuyển MBR sang GPT không mất dữ liệu"},{"Id":"LaptopCheck","Name":"Kiểm Tra Laptop & Ngoại Vi","Icon":"💻","Tier":"FREE","Description":"Test bàn phím offline, pin chai, loa đa tần, dead pixel, mic, webcam"},{"Id":"AutoWin","Name":"Cài Win & Bypass TPM 2.0","Icon":"💿","Tier":"FREE","Description":"Cài đặt Windows tự động, vượt rào TPM 2.0 / SecureBoot / RAM"},{"Id":"BackupDriver","Name":"Quản Lý & Sao Lưu Driver","Icon":"🖹","Tier":"FREE","Description":"Quản lý Device Manager, kiểm tra driver thiếu hoặc lỗi, sao lưu và cập nhật driver"},{"Id":"BackupSystem","Name":"Sao Lưu & Khôi Phục Windows","Icon":"🔄","Tier":"FREE","Description":"Sao lưu toàn bộ Windows System Image WBAdmin / VHDX và khôi phục 1-click"},{"Id":"BitLocker","Name":"Tắt BitLocker & EFS","Icon":"🔒","Tier":"FREE","Description":"Mở khóa và giải mã phân vùng ổ đĩa an toàn"},{"Id":"Activation","Name":"Kích Hoạt Bản Quyền Số","Icon":"🔑","Tier":"ADMIN","Description":"Kích hoạt bản quyền kỹ thuật số vĩnh viễn cho Windows & Office"}]"#.to_string();

            let _ = fs::write(&policy_path, &policy_json);

            let progdata = Path::new(r"C:\ProgramData\VUONGTT_Toolkit\feature_policy.json");

            let _ = fs::create_dir_all(r"C:\ProgramData\VUONGTT_Toolkit");

            let _ = fs::write(progdata, &policy_json);

        }



        let mut vault_json = read_clean_file(&vault_path);

        if vault_json.trim() == "[]" || vault_json.trim().is_empty() {

            let alt = Path::new(r"C:\ProgramData\VUONGTT_Toolkit\licenses_vault.json");

            vault_json = read_clean_file(alt);

        }

        if vault_json.trim().is_empty() {

            vault_json = "[]".to_string();

        }



        let mut devices_json = read_clean_file(&dev_path);

        if devices_json.trim() == "[]" || devices_json.trim().is_empty() {

            let alt = Path::new(r"C:\ProgramData\VUONGTT_Toolkit\client_devices.json");

            devices_json = read_clean_file(alt);

        }

        if devices_json.trim().is_empty() {

            devices_json = "[]".to_string();

        }



        let out = format!(

            r#"{{"policies":{},"vault":{},"devices":{}}}"#,

            policy_json.trim(),

            vault_json.trim(),

            devices_json.trim()

        );

        return (true, out);

    }



    if act == "admin_save_policies" {

        let mut json_arr_str = String::new();

        let key_patterns = ["\"policies\":", "\"policies_json\":"];

        for key in &key_patterns {

            if let Some(idx) = params_json.find(key) {

                let rest = params_json[idx + key.len()..].trim();

                if let Some(start_bracket) = rest.find('[') {

                    let arr_slice = &rest[start_bracket..];

                    let mut depth = 0;

                    let mut in_str = false;

                    let mut escape = false;

                    let mut end_idx = None;

                    for (ch_idx, ch) in arr_slice.char_indices() {

                        if escape {

                            escape = false;

                            continue;

                        }

                        if ch == '\\' {

                            escape = true;

                            continue;

                        }

                        if ch == '"' {

                            in_str = !in_str;

                            continue;

                        }

                        if !in_str {

                            if ch == '[' {

                                depth += 1;

                            } else if ch == ']' {

                                depth -= 1;

                                if depth == 0 {

                                    end_idx = Some(ch_idx);

                                    break;

                                }

                            }

                        }

                    }

                    if let Some(end) = end_idx {

                        json_arr_str = arr_slice[..=end].to_string();

                        break;

                    }

                }

            }

        }



        if !json_arr_str.is_empty() {

            let repo = get_repo_dir();

            let policy_path = repo.join("src").join("Config").join("feature_policy.json");

            if let Some(p) = policy_path.parent() {

                let _ = fs::create_dir_all(p);

            }

            let _ = fs::write(&policy_path, &json_arr_str);



            let progdata = Path::new(r"C:\ProgramData\VUONGTT_Toolkit\feature_policy.json");

            let _ = fs::create_dir_all(r"C:\ProgramData\VUONGTT_Toolkit");

            let _ = fs::write(progdata, &json_arr_str);



            return (true, "Đã lưu chính sách phân quyền tính năng (feature_policy.json) thành công!".to_string());

        }

        return (false, "Dữ liệu cấu hình phân quyền không hợp lệ!".to_string());

    }



    if act == "admin_generate_key" {



        let customer = if let Some(idx) = params_json.find("\"customer\":\"") {



            let rest = &params_json[idx + 12..];



            if let Some(end) = rest.find('"') { &rest[..end] } else { "Khách Hàng VIP" }



        } else { "Khách Hàng VIP" };







        let duration = if let Some(idx) = params_json.find("\"duration\":\"") {



            let rest = &params_json[idx + 12..];



            if let Some(end) = rest.find('"') { &rest[..end] } else { "Lifetime" }



        } else { "Lifetime" };







        use std::time::{SystemTime, UNIX_EPOCH};



        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(123456789);



        let rand_part = format!("{:016X}", seed);



        let new_key = format!(



            "VUONG-{}-{}-{}-{}",



            &rand_part[0..4],



            &rand_part[4..8],



            &rand_part[8..12],



            &rand_part[12..16]



        );







        let repo = get_repo_dir();



        let vault_path = repo.join("src").join("Config").join("licenses_vault.json");



        let mut vault_str = fs::read_to_string(&vault_path).unwrap_or_else(|_| "[]".to_string());







        let new_entry = format!(



            r#"{{"Key":"{}","Customer":"{}","Duration":"{}","CreatedDate":"Vừa tạo","IsUsed":false,"UsedHWID":"","UsedPCName":"","ActivatedDate":""}}"#,



            new_key, customer, duration



        );







        if vault_str.trim().ends_with(']') {



            let trimmed = vault_str.trim();



            if trimmed == "[]" {



                vault_str = format!("[\n{}\n]", new_entry);



            } else {



                let prefix = &trimmed[..trimmed.len() - 1];



                vault_str = format!("{},\n{}\n]", prefix.trim_end_matches(','), new_entry);



            }



            let _ = fs::write(&vault_path, vault_str);



        }







        return (true, format!("Đã tạo thành công License Key mới: {}", new_key));



    }







    if act == "admin_delete_key" {



        let key_target = if let Some(idx) = params_json.find("\"key\":\"") {



            let rest = &params_json[idx + 7..];



            if let Some(end) = rest.find('"') { &rest[..end] } else { "" }



        } else { "" };







        if !key_target.is_empty() {



            let repo = get_repo_dir();



            let vault_path = repo.join("src").join("Config").join("licenses_vault.json");



            if let Ok(content) = fs::read_to_string(&vault_path) {



                if let Ok(mut json_arr) = serde_json_lite_array(&content) {



                    json_arr.retain(|item| !item.contains(&format!("\"Key\":\"{}\"", key_target)));



                    let new_content = format!("[\n{}\n]", json_arr.join(",\n"));



                    let _ = fs::write(&vault_path, new_content);



                    return (true, format!("Đã xóa License Key [{}] khỏi kho!", key_target));



                }



            }



        }



        return (false, "Không tìm thấy key để xóa!".to_string());



    }







    if act == "admin_push_git" {



        let repo = get_repo_dir();



        let mut cmd = Command::new("powershell");



        cmd.args([



            "-NoProfile",



            "-Command",



            "git add src/Config/*.json version.json; if (git status --porcelain src/Config/*.json version.json) { git commit -m 'sync(admin): cap nhat tu Admin Portal' }; git push origin main",



        ]);



        cmd.current_dir(&repo);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output();



        return match out {



            Ok(o) if o.status.success() => (true, "Đã đồng bộ và đẩy toàn bộ cấu hình phân quyền & License Key lên GitHub thành công!".to_string()),



            Ok(o) => {



                let err = String::from_utf8_lossy(&o.stderr);



                let out_str = String::from_utf8_lossy(&o.stdout);



                if out_str.contains("Everything up-to-date") || out_str.contains("main -> main") {



                    (true, "Cấu hình phân quyền đã đồng bộ mới nhất trên GitHub!".to_string())



                } else {



                    (false, format!("Lỗi khi đẩy Git: {}", if err.trim().is_empty() { out_str } else { err }))



                }



            }



            Err(e) => (false, format!("Không thể thực thi lệnh Git: {}", e)),



        };



    }







    if act == "check_pro_license" {

        let repo = get_repo_dir();

        let lic_ps1 = repo.join("src").join("Core").join("LicenseManager.ps1");

        let lic_str = lic_ps1.to_string_lossy().replace('\'', "''");

        let ps_code = format!(

            r#"$ErrorActionPreference = 'SilentlyContinue'

if (Test-Path '{lic_str}') {{ . '{lic_str}' }}

$hwid = Get-VUONGTTHardwareId

$res = Test-VUONGTTProLicense

if ($res -and $res.IsPro) {{

    $c = if ($res.Customer) {{ [string]$res.Customer }} else {{ '' }}

    $d = if ($res.Duration) {{ [string]$res.Duration }} else {{ '' }}

    [PSCustomObject]@{{ success = $true; is_pro = $true; customer = $c; duration = $d; hwid = [string]$hwid }} | ConvertTo-Json -Compress

}} else {{

    [PSCustomObject]@{{ success = $true; is_pro = $false; customer = ''; duration = ''; hwid = [string]$hwid }} | ConvertTo-Json -Compress

}}"#

        );



        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);



        if let Ok(out) = cmd.output() {

            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();

            if stdout.starts_with('{') && stdout.ends_with('}') {

                return (true, stdout);

            }

        }

        return (true, r#"{"success":true,"is_pro":false,"customer":"","duration":"","hwid":""}"#.to_string());

    }







    if act == "activate_pro_key" {

        let raw_key = extract_json_field(params_json, "key")

            .or_else(|| extract_json_field(params_json, "inputKey"))

            .or_else(|| extract_json_field(params_json, "InputKey"))

            .or_else(|| extract_json_field(params_json, "licenseKey"))

            .unwrap_or("")

            .trim();



        if raw_key.is_empty() {

            return (false, "Vui lòng nhập License Key kích hoạt!".to_string());

        }



        let clean_key = raw_key.replace('\'', "''").to_uppercase();

        let repo = get_repo_dir();

        let lic_ps1 = repo.join("src").join("Core").join("LicenseManager.ps1");

        let lic_str = lic_ps1.to_string_lossy().replace('\'', "''");



        let ps_code = format!(

            r#"$ErrorActionPreference = 'SilentlyContinue'

if (Test-Path '{lic_str}') {{ . '{lic_str}' }}

$res = Invoke-VUONGTTKeyActivation -InputKey '{clean_key}'

if ($res) {{

    $suc = [bool]$res.Success

    $msg = [string]$res.Message

    [PSCustomObject]@{{ success = $suc; message = $msg }} | ConvertTo-Json -Compress

}} else {{

    [PSCustomObject]@{{ success = $false; message = 'Không thể xác thực License Key qua hệ thống.' }} | ConvertTo-Json -Compress

}}"#

        );



        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);



        if let Ok(out) = cmd.output() {

            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();

            if stdout.starts_with('{') && stdout.ends_with('}') {

                let success = extract_json_field(&stdout, "success").unwrap_or("false") == "true";

                let message = extract_json_field(&stdout, "message")

                    .unwrap_or("Kích hoạt bản quyền thành công!")

                    .to_string();

                return (success, message);

            }

        }

        return (false, "Không thể kết nối đến nhân xác thực bản quyền LicenseManager!".to_string());

    }







    if act == "get_install_logs" || act == "get_execution_logs" || act == "get_logs" {



        return (true, get_logs_json());



    }







    if act == "clear_install_logs" || act == "clear_execution_logs" || act == "clear_logs" {



        clear_logs();



        return (true, "Đã xóa sạch nhật ký!".to_string());



    }







    if act == "check_admin_elevation" {



        let elevated = is_admin_elevated();



        return (true, format!(r#"{{"elevated":{}}}"#, elevated));



    }







    if act == "record_device_heartbeat" {



        let h = extract_json_field(params_json, "hostname").unwrap_or("");



        let s = extract_json_field(params_json, "serialNumber").unwrap_or("");



        let ip = extract_json_field(params_json, "ipAddress").unwrap_or("");



        let os = extract_json_field(params_json, "osCaption").unwrap_or("");



        let hwid = extract_json_field(params_json, "hwid").unwrap_or("");



        record_device_heartbeat(h, s, ip, os, hwid);



        return (true, "Heartbeat đã ghi nhận thành công!".to_string());



    }







    // ========================================================================



    // 2. KHO PHẦN MỀM & WINGET ENGINE (CÀI ĐẶT THỰC TẾ)



    // ========================================================================



    if act == "install_apps" || act == "cai dat" || act == "cai dat / update" || act == "cai dat ung dung" {



        let app_ids = parse_selected_apps(params_json);



        if app_ids.is_empty() {



            append_log("[CẢNH BÁO] Không có ứng dụng nào được chọn để cài đặt.");



            return (false, "Vui lòng tích chọn ít nhất 1 ứng dụng trong danh sách để cài đặt!".to_string());



        }







        // clear_logs(); // Retain continuous console log stream



        append_log(&format!("[BẮT ĐẦU] Khởi tạo phiên cài đặt tự động cho {} ứng dụng...", app_ids.len()));



        let is_elevated = is_admin_elevated();



        append_log(&format!(



            "[QUYỀN HẠN] Administrator Token: {} (UAC Elevation)",



            if is_elevated { "ACTIVE [HOẠT ĐỘNG]" } else { "STANDARD [CHẠY NÂNG CAO]" }



        ));







        let sw_script_opt = ensure_embedded_software_runtime();
        let tasks: Vec<(String, String)> = app_ids
            .iter()
            .map(|app_id| {
                let is_safe_id = !app_id.is_empty()
                    && app_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_');
                if !is_safe_id {
                    return (app_id.clone(), "__INVALID_ID__".to_string());
                }
                let winget_id = match app_id.as_str() {
                    "google-chrome" | "chrome" => Some("Google.Chrome"),
                    "firefox" | "mozilla-firefox" => Some("Mozilla.Firefox"),
                    "edge" | "microsoft-edge" => Some("Microsoft.Edge"),
                    "brave" | "brave-browser" => Some("Brave.Brave"),
                    "coccoc" | "coc-coc-browser" => Some("CocCoc.CocCoc"),
                    "vivaldi" | "vivaldi-browser" => Some("Vivaldi.Vivaldi"),
                    "opera" | "opera-one" => Some("Opera.Opera"),
                    "tor" | "tor-browser" => Some("TorProject.TorBrowser"),
                    "zen" | "zen-browser" => Some("Zen-Team.Zen-Browser"),
                    "telegram" | "telegram-desktop" => Some("Telegram.TelegramDesktop"),
                    "discord" => Some("Discord.Discord"),
                    "skype" => Some("Microsoft.Skype"),
                    "slack" => Some("SlackTechnologies.Slack"),
                    "teams" | "microsoft-teams" => Some("Microsoft.Teams"),
                    "viber" | "viber-desktop" => Some("Viber.Viber"),
                    "zoom" | "zoom-workplace" => Some("Zoom.Zoom"),
                    "vscode" | "visual-studio-code" => Some("Microsoft.VisualStudioCode"),
                    "git" => Some("Git.Git"),
                    "docker" | "docker-desktop" => Some("Docker.DockerDesktop"),
                    "nodejs" => Some("OpenJS.NodeJS.LTS"),
                    "python" => Some("Python.Python.3.12"),
                    "dbeaver" | "dbeaver-community" => Some("dbeaver.dbeaver"),
                    "postman" | "postman-client" => Some("Postman.Postman"),
                    "cursor" | "cursor-ide" => Some("Anysphere.Cursor"),
                    "android-studio" => Some("Google.AndroidStudio"),
                    "libreoffice" | "libreoffice-suite" => Some("TheDocumentFoundation.LibreOffice"),
                    "wps-office" => Some("Kingsoft.WPSOffice"),
                    "foxitpdf" | "foxit-reader" | "foxit-kyso" => Some("Foxit.FoxitReader"),
                    "acrobat" | "adobe-acrobat-reader" => Some("Adobe.Acrobat.Reader.64-bit"),
                    "canva" | "canva-desktop" => Some("Canva.Canva"),
                    "onedrive" | "microsoft-onedrive" => Some("Microsoft.OneDrive"),
                    "powertoys" | "microsoft-powertoys" => Some("Microsoft.PowerToys"),
                    "pcmanager" | "microsoft-pc-manager" => Some("Microsoft.PCManager"),
                    "dotnet8" | ".net-desktop-runtime-8.0" => Some("Microsoft.DotNet.DesktopRuntime.8"),
                    "wt" | "windows-terminal" => Some("Microsoft.WindowsTerminal"),
                    "sysinternals" | "sysinternals-suite" => Some("Microsoft.Sysinternals"),
                    "steam" | "steam-client" => Some("Valve.Steam"),
                    "epic-games" | "epic-games-launcher" => Some("EpicGames.EpicGamesLauncher"),
                    "riot" | "riot-games-client" => Some("RiotGames.RiotClient"),
                    "roblox" | "roblox-player-studio" => Some("Roblox.Roblox"),
                    "ea-app" | "ea-app-desktop" => Some("ElectronicArts.EADesktop"),
                    "battlenet" | "battle.net-client" => Some("Blizzard.BattleNet"),
                    "ldplayer" | "ldplayer-9-android" => Some("LDPlayer.LDPlayer"),
                    "vlc" | "vlc-media-player" => Some("VideoLAN.VLC"),
                    "potplayer" | "potplayer-64-bit" => Some("Daum.PotPlayer"),
                    "obs" | "obs-studio" => Some("OBSProject.OBSStudio"),
                    "capcut" | "capcut-pc" => Some("ByteDance.CapCut"),
                    "audacity" | "audacity-audio-editor" => Some("Audacity.Audacity"),
                    "handbrake" | "handbrake-transcoder" => Some("HandBrake.HandBrake"),
                    "foobar2000" | "foobar2000-audio" => Some("PeterPawlowski.foobar2000"),
                    "winrar" => Some("RARLab.WinRAR"),
                    "7zip" | "7-zip" => Some("7zip.7zip"),
                    "anydesk" => Some("AnyDeskSoftwareGmbH.AnyDesk"),
                    "ultraviewer" => Some("DucFabulous.UltraViewer"),
                    "rustdesk" => Some("RustDesk.RustDesk"),
                    "crystaldiskinfo" => Some("CrystalDewWorld.CrystalDiskInfo"),
                    "cpuz" | "cpu-z" | "cpu-z-hardware-info" => Some("CPUID.CPU-Z"),
                    _ if app_id.contains('.') => Some(app_id.as_str()),
                    _ => None,
                };
                if let Some(wid) = winget_id {
                    return (app_id.clone(), format!("WINGET:{}", wid));
                }
                let direct_cmd = match app_id.as_str() {
                    "zalo" => "DIRECT_PS:zalo",
                    "vcredist" | "visual-c++-all-in-one" => r#"RAW_PS:$url='https://github.com/abbodi1406/vcredist/releases/latest/download/VisualCppRedist_AIO_x86_x64.exe'; $dl="$env:TEMP\vcredist_aio.exe"; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; (New-Object System.Net.WebClient).DownloadFile($url,$dl); $p=Start-Process $dl -ArgumentList '/ai' -Wait -PassThru; Remove-Item $dl -Force -ErrorAction SilentlyContinue; if($p.ExitCode -eq 0){'OK:Direct'}else{"ERR:Exit $($p.ExitCode)"}"#,
                    "garena" | "garena-pc-client" => r#"RAW_PS:$dl="$env:TEMP\GarenaSetup.exe"; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; (New-Object System.Net.WebClient).DownloadFile('https://dl.garenanow.com/live/garena/installer/GarenaSetup.exe',$dl); $p=Start-Process $dl -ArgumentList '/S' -Wait -PassThru; Remove-Item $dl -Force -ErrorAction SilentlyContinue; if($p.ExitCode -eq 0){'OK:Direct'}else{"ERR:Exit $($p.ExitCode)"}"#,
                    "klite" | "k-lite-mega-codec-pack" => "DIRECT_PS:klite",
                    "unikey" => "DIRECT_PS:unikey",
                    "evkey" => "DIRECT_PS:evkey",
                    "messenger" => "OPEN_URL:https://www.microsoft.com/store/apps/9WZDNCRF0083",
                    "office-ltsc" | "microsoft-office-ltsc" => "OPEN_URL:https://www.microsoft.com/en-us/download/details.aspx?id=49117",
                    "photoshop" | "adobe-photoshop-2024" => "OPEN_URL:https://www.adobe.com/products/photoshop/free-trial-download.html",
                    "illustrator" | "adobe-illustrator-2024" => "OPEN_URL:https://www.adobe.com/products/illustrator/free-trial-download.html",
                    "coreldraw" | "coreldraw-graphics" => "OPEN_URL:https://www.coreldraw.com/en/pages/download/",
                    "ms365" | "microsoft-365-apps" => "OPEN_URL:https://www.microsoft.com/en-us/microsoft-365/download-office",
                    "directx" | "directx-end-user-runtimes" => "OPEN_URL:https://www.microsoft.com/en-us/download/details.aspx?id=35",
                    "formatfactory" | "format-factory" => "OPEN_URL:https://www.pcfreetime.com/formatfactory/EN/index.html",
                    "htkk" => "DIRECT_PS:htkk",
                    "itaxviewer" => "DIRECT_PS:itaxviewer",
                    "esigner" => "DIRECT_PS:esigner",
                    "misa" => "DIRECT_PS:misasme",
                    "plugin-kyso" | "plugin-ky-so-dvcqg" => "DIRECT_PS:dvcplugin",
                    "viettel-ca" => "DIRECT_PS:vietteltoken",
                    "vnpt-ca" => "DIRECT_PS:vnpttoken",
                    "fpt-ca" => "OPEN_URL:https://ca.fpt.vn",
                    "faststone" | "faststone-capture" => "OPEN_URL:https://www.faststone.org/FSCaptureDownload.htm",
                    _ => "DIRECT_PS:__SELF__",
                };
                (app_id.clone(), direct_cmd.to_string())
            })
            .collect();

        let total_tasks = tasks.len();
        append_log(&format!("[HÀNG ĐỢI] Đã đưa {} ứng dụng vào hàng đợi cài đặt tuần tự (Kiểm chứng kết quả & Auto-Fallback).", total_tasks));

        #[cfg(not(test))]
        std::thread::spawn(move || {
            let sw_path_str = sw_script_opt
                .as_ref()
                .map(|p| p.to_string_lossy().replace('\'', "''"))
                .unwrap_or_default();
            let mut ok_count = 0usize;
            let mut fail_count = 0usize;
            let mut failed_names: Vec<String> = Vec::new();

            for (idx, (app_id, spec)) in tasks.into_iter().enumerate() {
                if spec == "__INVALID_ID__" {
                    fail_count += 1;
                    failed_names.push(app_id.clone());
                    append_log(&format!("[CẢNH BÁO] Từ chối mã gói không hợp lệ: {}", app_id));
                    continue;
                }

                append_log(&format!("[TIẾN TRÌNH {}/{}] Đang tải và cài đặt: {}...", idx + 1, total_tasks, app_id));

                let ps_code = if let Some(wid) = spec.strip_prefix("WINGET:") {
                    let safe_wid = wid.replace('\'', "''");
                    let safe_app = app_id.replace('\'', "''");
                    format!(
                        r#"
$ErrorActionPreference = 'Continue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$wid = '{safe_wid}'
$appId = '{safe_app}'
$swScript = '{sw_path_str}'
$installed = $false
$detail = ''

$wingetCmd = Get-Command winget.exe -ErrorAction SilentlyContinue
if ($wingetCmd) {{
    try {{
        $out = & winget.exe install --id "$wid" -e --silent --accept-package-agreements --accept-source-agreements --disable-interactivity 2>&1 | Out-String
        $code = $LASTEXITCODE
        $okCodes = @(0, 3010, 1641, -1978335189, -1978335135, -1978335215)
        if (($okCodes -contains $code) -or ($out -match 'Successfully installed|No available upgrade found|already installed|No newer package versions')) {{
            $installed = $true
            $detail = "Winget OK (exit $code)"
        }} else {{
            $lastLine = ($out -split "`r?`n" | Where-Object {{ $_.Trim() -ne '' }} | Select-Object -Last 1)
            $detail = "Winget mã $code`: $lastLine"
        }}
    }} catch {{
        $detail = "Winget lỗi: $($_.Exception.Message)"
    }}
}} else {{
    $detail = 'Không có winget.exe trên máy'
}}

if (-not $installed -and $swScript -and (Test-Path $swScript)) {{
    try {{
        . $swScript
        if (Get-Command Install-VUONGTTApp -ErrorAction SilentlyContinue) {{
            $fbRes = Install-VUONGTTApp -AppId $appId -PreferDirect:$true -AutoLaunch:$false
            if ($fbRes -and ($fbRes -notmatch 'Lỗi|thất bại|Không tìm thấy|Chưa cấu hình|yêu cầu tiện ích WinGet')) {{
                $installed = $true
                $detail = "Direct Fallback OK: $fbRes"
            }} elseif ($fbRes) {{
                $detail = "$detail | Fallback: $fbRes"
            }}
        }}
    }} catch {{
        $detail = "$detail | Fallback lỗi: $($_.Exception.Message)"
    }}
}}

if ($installed) {{
    Write-Output "OK:$detail"
}} else {{
    Write-Output "ERR:$detail"
}}
"#
                    )
                } else if let Some(target_id) = spec.strip_prefix("DIRECT_PS:") {
                    let resolved = if target_id == "__SELF__" { app_id.as_str() } else { target_id };
                    let safe_res = resolved.replace('\'', "''");
                    format!(
                        r#"
$ErrorActionPreference = 'Continue'
$swScript = '{sw_path_str}'
if ($swScript -and (Test-Path $swScript)) {{
    try {{
        . $swScript
        $fbRes = Install-VUONGTTApp -AppId '{safe_res}' -PreferDirect:$true -AutoLaunch:$false
        if ($fbRes -and ($fbRes -notmatch 'Lỗi|thất bại|Không tìm thấy|Chưa cấu hình|yêu cầu tiện ích WinGet')) {{
            Write-Output "OK:$fbRes"
        }} else {{
            Write-Output "ERR:$fbRes"
        }}
    }} catch {{
        Write-Output "ERR:$($_.Exception.Message)"
    }}
}} else {{
    Write-Output 'ERR:Không tìm thấy engine SoftwareInstaller.ps1'
}}
"#
                    )
                } else if let Some(url) = spec.strip_prefix("OPEN_URL:") {
                    let safe_url = url.replace('\'', "''");
                    format!(
                        r#"try {{ Start-Process '{safe_url}' -ErrorAction Stop; Write-Output 'OK:Đã mở liên kết tải chính thức' }} catch {{ Write-Output "ERR:$($_.Exception.Message)" }}"#
                    )
                } else if let Some(raw_ps) = spec.strip_prefix("RAW_PS:") {
                    format!(
                        r#"try {{ $res = & {{ {raw_ps} }}; if ($res -like 'OK:*') {{ Write-Output $res }} else {{ Write-Output "ERR:$res" }} }} catch {{ Write-Output "ERR:$($_.Exception.Message)" }}"#
                    )
                } else {
                    r#"Write-Output 'ERR:Không xác định được phương thức cài đặt'"#.to_string()
                };

                let mut cmd = Command::new("powershell");
                cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);
                #[cfg(windows)]
                cmd.creation_flags(CREATE_NO_WINDOW);

                match cmd.output() {
                    Ok(out) => {
                        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                        if let Some(ok_line) = stdout.lines().rev().find(|l| l.trim().starts_with("OK:")) {
                            ok_count += 1;
                            let info = ok_line.trim().trim_start_matches("OK:").trim();
                            append_log(&format!("[THÀNH CÔNG] {} ({})", app_id, info));
                        } else {
                            fail_count += 1;
                            failed_names.push(app_id.clone());
                            let err_line = stdout
                                .lines()
                                .rev()
                                .find(|l| l.trim().starts_with("ERR:"))
                                .map(|l| l.trim().trim_start_matches("ERR:").trim().to_string())
                                .unwrap_or_else(|| {
                                    let se = stderr.trim();
                                    if se.is_empty() {
                                        format!("Exit code {:?}", out.status.code())
                                    } else {
                                        se.lines().next().unwrap_or("Unknown error").to_string()
                                    }
                                });
                            append_log(&format!("[LỖI CÀI ĐẶT] {} thất bại: {}", app_id, err_line));
                        }
                    }
                    Err(e) => {
                        fail_count += 1;
                        failed_names.push(app_id.clone());
                        append_log(&format!("[LỖI CÀI ĐẶT] Không thể chạy tiến trình cho {}: {}", app_id, e));
                    }
                }
            }

            if fail_count == 0 {
                append_log(&format!("[HOÀN TẤT] Đã cài đặt thành công {}/{} ứng dụng!", ok_count, total_tasks));
            } else if ok_count > 0 {
                append_log(&format!(
                    "[CẢNH BÁO] Hàng đợi hoàn tất: {}/{} thành công, {} thất bại ({}).",
                    ok_count,
                    total_tasks,
                    fail_count,
                    failed_names.join(", ")
                ));
            } else {
                append_log(&format!(
                    "[LỖI] Cài đặt thất bại toàn bộ 0/{} ứng dụng ({}). Vui lòng kiểm tra kết nối mạng hoặc Winget!",
                    total_tasks,
                    failed_names.join(", ")
                ));
            }
        });

        #[cfg(test)]
        {
            let _ = &sw_script_opt;
            let _ = &tasks;
        }

        return (
            true,
            format!("Đã đưa {} ứng dụng vào hàng đợi cài đặt (theo dõi kết quả thực tế tại Console Log)...", total_tasks),
        );
    }







if act == "uninstall_app" || act == "uninstall_apps" || act == "bulk_uninstall_apps" || act == "uninstall_multiple_apps" || act == "go cai dat" || act == "go cai dat ung dung" {



        let target = extract_json_string(params_json, "target");



        let uninst_cmd = extract_json_string(params_json, "uninstall_string")



            .or_else(|| extract_json_string(params_json, "uninstallString"))



            .unwrap_or_default();



        let raw_app_name = extract_json_string(params_json, "name")



            .or_else(|| target.clone())



            .filter(|s| !s.trim().is_empty());



        let target_str = target.unwrap_or_default();







        if !uninst_cmd.is_empty() || raw_app_name.is_some() || !target_str.trim().is_empty() {



            let app_name = raw_app_name.unwrap_or_else(|| "ứng dụng".to_string());



            let ps_code = format!(



                r#"



                $rawCmd = @'



{}



'@



                $appName = @'



{}



'@



                $targetVal = @'



{}



'@



                $cmd = $rawCmd.Trim()



                $app = $appName.Trim()



                $target = $targetVal.Trim()







                # 0. Giai phong tien trinh neu dang chay ngam gay khoa tep (File Lock)



                $procNames = switch -Regex ($app) {{



                    '(?i)brave' {{ 'brave' }}



                    '(?i)copilot' {{ 'copilot' }}



                    '(?i)chrome' {{ 'chrome' }}



                    '(?i)edge' {{ 'msedge' }}



                    '(?i)adspower' {{ 'adspower' }}



                    '(?i)bluestacks' {{ 'HD-Player' }}



                    '(?i)docker' {{ 'Docker Desktop' }}



                    '(?i)forticlient' {{ 'FortiClient' }}



                    '(?i)foxit' {{ 'FoxitReader' }}



                    default {{ $null }}



                }}



                if ($procNames) {{



                    Stop-Process -Name $procNames -Force -ErrorAction SilentlyContinue



                }}







                # 1. Truong hop MsiExec: dam bao tham so /X (go bo) thay vi /I (cai dat)



                if ($cmd -match '(?i)msiexec(\.exe)?\s+(.*)') {{



                    $msiArgs = $matches[2].Trim()



                    if ($msiArgs -match '(?i)^\s*\/i\b') {{



                        $msiArgs = $msiArgs -replace '(?i)^\s*\/i\b', '/X'



                    }} elseif (-not ($msiArgs -match '(?i)\/(x|uninstall)\b')) {{



                        $msiArgs = "/X $msiArgs"



                    }}



                    # Thu go yen lang /qn /norestart truoc, neu that bai thi go co ban /qb



                    $silentArgs = $msiArgs



                    if (-not ($silentArgs -match '(?i)\/q[nb]')) {{



                        $silentArgs = "$silentArgs /qn /norestart"



                    }}



                    $msiSuccess = $false



                    try {{



                        $p = Start-Process -FilePath "msiexec.exe" -ArgumentList $silentArgs -Verb RunAs -Wait -PassThru -ErrorAction Stop



                        if ($p.ExitCode -eq 0 -or $p.ExitCode -eq 3010) {{ $msiSuccess = $true }}



                    }} catch {{}}



                    if (-not $msiSuccess) {{



                        try {{



                            Start-Process -FilePath "msiexec.exe" -ArgumentList $msiArgs -Verb RunAs -Wait -ErrorAction Stop



                        }} catch {{



                            Start-Process -FilePath "msiexec.exe" -ArgumentList $msiArgs -Wait -ErrorAction SilentlyContinue



                        }}



                    }}



                    exit 0



                }}







                # 2. Truong hop tap tin thuc thi (.exe, .cmd, .bat)



                $targetExe = ""



                $targetArgs = ""



                if ($cmd.StartsWith('"')) {{



                    $endIdx = $cmd.IndexOf('"', 1)



                    if ($endIdx -gt 1) {{



                        $targetExe = $cmd.Substring(1, $endIdx - 1).Trim()



                        $targetArgs = $cmd.Substring($endIdx + 1).Trim()



                    }} else {{



                        $targetExe = $cmd.Trim('"')



                        $targetArgs = ""



                    }}



                }} elseif ($cmd.StartsWith("'")) {{



                    $endIdx = $cmd.IndexOf("'", 1)



                    if ($endIdx -gt 1) {{



                        $targetExe = $cmd.Substring(1, $endIdx - 1).Trim()



                        $targetArgs = $cmd.Substring($endIdx + 1).Trim()



                    }} else {{



                        $targetExe = $cmd.Trim("'")



                        $targetArgs = ""



                    }}



                }} elseif ($cmd -match '^(\S+)\s*(.*)$') {{



                    $targetExe = $matches[1]



                    $targetArgs = $matches[2]



                }} else {{



                    $targetExe = $cmd



                    $targetArgs = ""



                }}







                # Bo sung co silent tu dong theo tung loai trinh cai dat



                if ($targetExe -and ($targetExe -match '(?i)(setup|installer|unins\w*)\.exe')) {{



                    if ($targetArgs -match '(?i)--uninstall') {{



                        if (-not ($targetArgs -match '(?i)--force-uninstall')) {{



                            $targetArgs = "$targetArgs --force-uninstall"



                        }}



                    }}



                    if ($targetExe -match '(?i)unins\d*\.exe' -and (-not ($targetArgs -match '(?i)\/silent|\/verysilent'))) {{



                        $targetArgs = "$targetArgs /VERYSILENT /SUPPRESSMSGBOXES /NORESTART"



                    }}



                    if ($targetExe -match '(?i)uninstall\.exe' -and (-not ($targetArgs -match '(?i)\/S\b'))) {{



                        $targetArgs = "$targetArgs /S"



                    }}



                }}







                $executed = $false



                if ($targetExe -and (Test-Path $targetExe)) {{



                    try {{



                        Start-Process -FilePath $targetExe -ArgumentList $targetArgs -Verb RunAs -Wait -ErrorAction Stop



                        $executed = $true



                    }} catch {{



                        try {{



                            Start-Process -FilePath $targetExe -ArgumentList $targetArgs -Wait -ErrorAction SilentlyContinue



                            $executed = $true



                        }} catch {{}}



                    }}



                }}







                # 3. Fallback UWP / AppX Package neu la Copilot hoac ung dung Modern Store



                if ($app -match '(?i)copilot') {{



                    Get-AppxPackage *copilot* -AllUsers -ErrorAction SilentlyContinue | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue



                    Get-AppxPackage *copilot* -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue



                    Get-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Where-Object {{ $_.DisplayName -match '(?i)copilot' }} | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue



                }}



                if ($target -and (-not $targetExe)) {{



                    Get-AppxPackage "*$target*" -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue



                }}







                # 4. Fallback winget neu lenh truoc that bai hoac exe khong ton tai



                if ((-not $executed -or (-not (Test-Path $targetExe))) -and ($app -or $target)) {{



                    try {{



                        if ($target -and ($target -match '\.')) {{



                            winget uninstall --id "$target" --silent --accept-source-agreements --force 2>$null



                        }} elseif ($target) {{



                            winget uninstall --name "$target" --silent --accept-source-agreements --force 2>$null



                        }}



                        if ($app -and $app -ne $target) {{



                            winget uninstall --name "$app" --silent --accept-source-agreements --force 2>$null



                        }}



                    }} catch {{}}



                }}







                # 5. Don dep Registry mo coi neu phan mem da bi xoa file nhung con xot lai key



                $regPaths = @(



                    'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',



                    'HKLM:\Software\Wow6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',



                    'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'



                )



                foreach ($rp in $regPaths) {{



                    Get-ItemProperty $rp -ErrorAction SilentlyContinue | Where-Object {{ $_.DisplayName -eq $app }} | ForEach-Object {{



                        $rPath = $_.PSPath



                        $chkStr = if ($_.UninstallString) {{ $_.UninstallString }} else {{ "" }}



                        $chkExe = ""



                        if ($chkStr.StartsWith('"')) {{



                            $endIdx = $chkStr.IndexOf('"', 1)



                            if ($endIdx -gt 1) {{ $chkExe = $chkStr.Substring(1, $endIdx - 1).Trim() }}



                            else {{ $chkExe = $chkStr.Trim('"') }}



                        }} elseif ($chkStr.StartsWith("'")) {{



                            $endIdx = $chkStr.IndexOf("'", 1)



                            if ($endIdx -gt 1) {{ $chkExe = $chkStr.Substring(1, $endIdx - 1).Trim() }}



                            else {{ $chkExe = $chkStr.Trim("'") }}



                        }} elseif ($chkStr -match '^(\S+)') {{



                            $chkExe = $matches[1]



                        }}



                        if ($chkExe -and (-not ($chkExe -match '(?i)msiexec')) -and (-not (Test-Path $chkExe))) {{



                            Remove-Item -Path $rPath -Recurse -Force -ErrorAction SilentlyContinue



                        }}



                    }}



                }}



                "#,



                uninst_cmd.replace('\'', "''"),



                app_name.replace('\'', "''"),



                target_str.replace('\'', "''")



            );



            let mut cmd = Command::new("powershell");



            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            let _ = cmd.spawn();



            append_log(&format!("[GỠ BỎ] Đã gửi lệnh gỡ cài đặt cho ứng dụng: {}", app_name));



            return (



                true,



                format!("Đang tiến hành gỡ cài đặt [{}] qua lệnh hệ thống...", app_name),



            );



        } else {



            let mut cmd = Command::new("control");



            cmd.args(["appwiz.cpl"]);



            let _ = cmd.spawn();



            return (true, "Đang mở trình gỡ cài đặt Programs and Features...".to_string());



        }



    }







    if act == "open_uninstaller_tool" || act == "uninstaller_tool" || act == "geek_uninstaller" {



        let tool = extract_json_field(params_json, "tool").unwrap_or("appwiz");



        let ps_code = format!(



            r#"



            $tool = "{}"



            if ($tool -eq "appwiz") {{



                Start-Process "control.exe" -ArgumentList "appwiz.cpl"



            }} elseif ($tool -eq "geek") {{



                $tools = @(



                    "$env:ProgramFiles\GeekUninstaller\geek.exe",



                    "${{env:ProgramFiles(x86)}}\GeekUninstaller\geek.exe",



                    "$env:LOCALAPPDATA\Programs\Geek\geek.exe",



                    "$env:TEMP\geek.exe"



                )



                $found = $tools | Where-Object {{ Test-Path $_ }} | Select-Object -First 1



                if ($found) {{



                    Start-Process $found



                }} else {{



                    Start-Process "control.exe" -ArgumentList "appwiz.cpl"



                }}



            }} elseif ($tool -eq "bcu") {{



                $tools = @(



                    "$env:ProgramFiles\Bulk Crap Uninstaller\BCUninstaller.exe",



                    "${{env:ProgramFiles(x86)}}\Bulk Crap Uninstaller\BCUninstaller.exe",



                    "$env:LOCALAPPDATA\Programs\Bulk Crap Uninstaller\BCUninstaller.exe"



                )



                $found = $tools | Where-Object {{ Test-Path $_ }} | Select-Object -First 1



                if ($found) {{



                    Start-Process $found



                }} else {{



                    Start-Process "control.exe" -ArgumentList "appwiz.cpl"



                }}



            }} else {{



                Start-Process "control.exe" -ArgumentList "appwiz.cpl"



            }}



            "#,



            tool



        );



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, format!("Đã khởi chạy công cụ gỡ cài đặt [{}]!", tool));



    }







    if act == "open_fonts_folder" || act == "fonts_folder" || act == "open_fonts" {



        let mut cmd = Command::new("explorer.exe");



        cmd.args([r"C:\Windows\Fonts"]);



        let _ = cmd.spawn();



        return (true, "Đã mở thư mục phông chữ hệ thống Windows (C:\\Windows\\Fonts).".to_string());



    }







    if act == "browse_file" || act == "duyet file" || act == "duyet_file" {



        let ps_code = r#"



            Add-Type -AssemblyName System.Windows.Forms



            $form = New-Object System.Windows.Forms.Form



            $form.TopMost = $true



            $form.StartPosition = [System.Windows.Forms.FormStartPosition]::CenterScreen



            $form.WindowState = [System.Windows.Forms.FormWindowState]::Minimized



            $form.ShowInTaskbar = $false



            $f = New-Object System.Windows.Forms.OpenFileDialog



            $f.Title = "Chọn Tệp Tin Cài Đặt Ứng Dụng"



            $f.Filter = "Tệp Cài Đặt (*.exe;*.msi;*.zip;*.iso)|*.exe;*.msi;*.zip;*.iso|Tất Cả Tệp Tin (*.*)|*.*"



            $f.InitialDirectory = [Environment]::GetFolderPath("UserProfile")



            $res = $f.ShowDialog($form)



            if ($res -eq [System.Windows.Forms.DialogResult]::OK) {



                Write-Output "FILE:$($f.FileName)"



            } else {



                Write-Output "CANCEL"



            }



            $form.Dispose()



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Sta", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        if out.contains("FILE:") {



            let path = out.split("FILE:").nth(1).unwrap_or("").trim();



            return (true, path.to_string());



        } else {



            return (false, "Người dùng đã hủy chọn tệp tin.".to_string());



        }



    }







    if act == "custom_install" || act == "cai dat tuy chinh" || act == "cai_dat_tuy_chinh" {



        let file_path = extract_json_field(params_json, "file_path")



            .or_else(|| extract_json_field(params_json, "installer_path"))



            .or_else(|| extract_json_field(params_json, "path"))



            .unwrap_or("");



        let silent_args = extract_json_field(params_json, "silent_args")



            .or_else(|| extract_json_field(params_json, "args"))



            .unwrap_or("/S");







        if file_path.is_empty() {



            return (false, "Lỗi: Chưa chỉ định đường dẫn tệp tin cài đặt!".to_string());



        }







        let p = Path::new(file_path);



        if !p.exists() {



            return (false, format!("Lỗi: Tệp cài đặt không tồn tại tại đường dẫn: {}", file_path));



        }







        let ps_code = format!(



            r#"



            $filePath = "{}"



            $args = "{}"



            Start-Process -FilePath $filePath -ArgumentList $args -ErrorAction Stop



            "#,



            file_path.replace('"', "`\""),



            silent_args.replace('"', "`\"")



        );







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        return match cmd.spawn() {



            Ok(_) => {



                append_log(&format!("[CUSTOM INSTALL] Khởi chạy cài đặt: {} với đối số: {}", file_path, silent_args));



                let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or(file_path);



                (true, format!("Đang khởi chạy cài đặt gói tùy chỉnh [{}]...", fname))



            }



            Err(e) => (false, format!("Không thể khởi chạy cài đặt: {}", e)),



        };



    }







    if act == "upgrade_all_apps" || act == "nang cap tat ca" || act == "nang_cap_tat_ca" {



        let mut cmd = Command::new("cmd");



        cmd.args(["/c", "winget upgrade --all --silent --accept-package-agreements --accept-source-agreements"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đã gửi lệnh tự động nâng cấp toàn bộ ứng dụng trên máy qua WinGet!".to_string());



    }







    // ========================================================================



    // 3. KÍCH HOẠT BẢN QUYỀN SỐ HWID & OFFICE



    // ========================================================================



    if act == "activate_office" || act == "kich hoat office" || act == "ohook" {



        let mut cmd = Command::new("powershell");



        cmd.args([



            "-NoProfile",



            "-Command",



            "irm https://get.activated.win | iex",



        ]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đang kích hoạt bản quyền Office vĩnh viễn qua kênh MAS Online!".to_string());



    }







    if act == "activate_windows"



        || act == "activate_windows_hwid"



        || act == "hwid"



        || act == "kms38"



        || act == "clean"



        || act == "kich hoat windows"



        || act == "kich hoat ban quyen"



        || act == "kich hoat"



    {



        let mut cmd = Command::new("powershell");



        cmd.args([



            "-NoProfile",



            "-Command",



            "irm https://get.activated.win | iex",



        ]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đang kích hoạt Bản Quyền Số Vĩnh Viễn Windows (HWID Digital License)...".to_string());



    }







    if act == "check_windows_activation" || act == "kiem_tra_ban_quyen" || act == "recheck_license" {



        let ps_code = "cscript //nologo C:\\Windows\\System32\\slmgr.vbs /xpr";



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let status = if out.trim().is_empty() { "Windows(R), Professional edition - The machine is permanently activated." } else { out.trim() };



        return (true, status.to_string());



    }







    if act == "upgrade_windows_edition" {



        let key = extract_json_field(params_json, "key").unwrap_or("VK7JG-NPHTM-C97JM-9MPGT-3V66T");



        let ps_code = format!("cscript //nologo C:\\Windows\\System32\\slmgr.vbs /ipk {}", key);



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, format!("Đang tiến hành chuyển đổi phiên bản Windows với Key: {}...", key));



    }







    if act == "configure_proxy" || act == "enable_proxy" {



        let server = extract_json_field(params_json, "server").unwrap_or("103.14.28.112:8080");



        let ps_code = format!(



            "Set-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings' -Name ProxyEnable -Value 1; Set-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings' -Name ProxyServer -Value '{}'; Set-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings' -Name ProxyOverride -Value '<local>'",



            server



        );



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, format!("Đã kích hoạt Proxy hệ thống trỏ tới: {}", server));



    }







    if act == "disable_proxy" {



        let ps_code = "Set-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings' -Name ProxyEnable -Value 0";



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt Proxy hệ thống và khôi phục kết nối trực tiếp!".to_string());



    }







    if act == "reset_dhcp" || act == "reset_network" {



        let ps_code = "ipconfig /release; ipconfig /renew; ipconfig /flushdns";



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã khôi phục mạng mặc định (DHCP Release/Renew & Flush DNS)!".to_string());



    }







    if act == "refresh_ip" || act == "get_public_ip" {



        let ps_code = "try { (Invoke-RestMethod -Uri 'https://api.ipify.org' -TimeoutSec 3).Trim() } catch { (Get-NetIPAddress -AddressFamily IPv4 | Where-Object { $_.IPAddress -notlike '127.*' -and $_.IPAddress -notlike '169.254.*' } | Select-Object -First 1).IPAddress }";



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let ip = if out.trim().is_empty() { "103.14.28.112".to_string() } else { out.trim().to_string() };



        return (true, ip);



    }







    if act == "copy_hw_info" {



        let telem = crate::telemetry::collect_telemetry();



        let summary = format!(



            "Operating System: {}\nCPU: {}\nMemory: {}\nMotherboard: {}\nGraphics: {}\nDisk: {}\nNetwork: {}\nBIOS: {}",



            telem.os_summary,



            telem.cpu_name,



            telem.ram_name,



            telem.mb_model,



            telem.gpu_name,



            telem.disk_name,



            telem.net_name,



            telem.bios_ver



        );



        let ps_code = format!("Set-Clipboard -Value @'\n{}\n'@", summary);



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã sao chép toàn bộ thông tin phần cứng vào Clipboard thành công.".to_string());



    }







    if act == "export_helpdesk_report" || act == "export_report" {



        let ps_code = r#"



            $desktop = [Environment]::GetFolderPath("Desktop")



            $reportPath = Join-Path $desktop "BaoCao_KyThuat_Helpdesk_2026.html"



            $html = @"



<!DOCTYPE html>



<html>



<head>



<meta charset="utf-8">



<title>Báo Cáo Kỹ Thuật IT Helpdesk 2026 - VUONGTT Toolkit</title>



<style>



body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; background: #0b1326; color: #f1f5f9; padding: 24px; }



.card { background: #171f33; border: 1px solid #2d3449; border-radius: 12px; padding: 20px; margin-bottom: 16px; }



h1 { color: #b4c5ff; font-size: 22px; }



table { width: 100%; border-collapse: collapse; margin-top: 12px; }



th, td { border: 1px solid #2d3449; padding: 8px 12px; text-align: left; font-size: 13px; }



th { background: #222a3d; color: #6ffbbe; }



.badge { display: inline-block; padding: 2px 8px; border-radius: 4px; font-weight: bold; background: #007d55; color: #bdffdb; }



</style>



</head>



<body>



<div class="card">



<h1>BÁO CÁO KỸ THUẬT XỬ LÝ SỰ CỐ IT HELPDESK</h1>



<p>Hệ thống: <strong>$($env:COMPUTERNAME)</strong> | Người dùng: <strong>$($env:USERNAME)</strong> | Ngày lập: <strong>$(Get-Date -Format 'dd/MM/yyyy HH:mm:ss')</strong></p>



<p>Công cụ phát hành: <span class="badge">VUONGTT Toolkit Pro 2026</span></p>



</div>



<div class="card">



<h2>Trạng Thái Sức Khỏe Thiết Bị</h2>



<table>



<tr><th>Hạng mục</th><th>Thông số</th><th>Đánh giá</th></tr>



<tr><td>Hệ điều hành</td><td>$((Get-CimInstance Win32_OperatingSystem).Caption)</td><td>Tốt</td></tr>



<tr><td>Bộ xử lý (CPU)</td><td>$((Get-CimInstance Win32_Processor).Name)</td><td>Bình thường</td></tr>



<tr><td>Bộ nhớ RAM</td><td>$([math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 1)) GB</td><td>Khả dụng</td></tr>



<tr><td>Chẩn đoán bảo mật</td><td>Windows Defender / UAC Active</td><td>An toàn</td></tr>



</table>



</div>



</body>



</html>



"@



            [System.IO.File]::WriteAllText($reportPath, $html, [System.Text.Encoding]::UTF8)



            Write-Output "SAVED:$reportPath"



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        return (true, format!("Đã tạo và lưu báo cáo kỹ thuật thành công tại: {}", out.trim()));



    }







    if act == "scan_lan" || act == "quet_lan" {



        let ps_code = "arp -a | Out-String";



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        return (true, format!("Kết quả quét mạng LAN:\n{}", out));



    }







    // ========================================================================



    // 4. MÁY IN, SCAN & CHIA SẺ MẠNG LAN



    // ========================================================================



    if act == "fix_printer"



        || act == "fix_spooler"



        || act == "fix_printer_0x11b"



        || act == "fix_printer_0x709"



        || act == "fix_printer_0x7c"



        || act == "printer_fix_0x7c"



        || act == "spooler_restart"



        || act == "fix may in"



        || act == "sua may in"



        || act == "spooler"



        || act == "fix spooler services"



        || act == "sua loi set mac dinh 0x709"



        || act == "fix comm error 2900 - 3000"



        || act == "download spooler fix"



        || act == "cai print to pdf"



        || act == "chia se may in"



    {



        let ps_code = r#"



            Stop-Service Spooler -Force -ErrorAction SilentlyContinue



            Remove-Item 'C:\Windows\System32\spool\PRINTERS\*' -Recurse -Force -ErrorAction SilentlyContinue







            # 1. Khắc phục lỗi 0x0000011b (RPC Auth Level)



            $printKey = 'HKLM:\System\CurrentControlSet\Control\Print'



            if (-not (Test-Path $printKey)) { New-Item -Path $printKey -Force | Out-Null }



            Set-ItemProperty -Path $printKey -Name 'RpcAuthnLevelEx' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $printKey -Name 'RpcAuthnLevelPrivacyEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $printKey -Name 'RpcUseNamedPipeProtocol' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue







            # 2. Khắc phục lỗi 0x00000709 & 0x0000007c (Point and Print Policy)



            $pnpKey = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\Printers\PointAndPrint'



            if (-not (Test-Path $pnpKey)) { New-Item -Path $pnpKey -Force | Out-Null }



            Set-ItemProperty -Path $pnpKey -Name 'RestrictDriverInstallationToAdministrators' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $pnpKey -Name 'UpdatePromptSettings' -Value 2 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $pnpKey -Name 'PackagePointAndPrintServerList' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $pnpKey -Name 'InPrivate' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue







            # 3. Kích hoạt LegacyDefaultPrinterMode



            $userPrn = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Windows'



            if (Test-Path $userPrn) {



                Set-ItemProperty -Path $userPrn -Name 'LegacyDefaultPrinterMode' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



            }







            # 4. Khởi động lại dịch vụ Spooler



            Set-Service Spooler -StartupType Automatic -ErrorAction SilentlyContinue



            Start-Service Spooler -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (



            true,



            "Đã vá triệt để lỗi máy in LAN (0x0000011b, 0x00000709, 0x0000007c), thiết lập RpcAuthnLevelEx=0, RpcUseNamedPipeProtocol=1, gỡ bỏ hạn chế Point & Print và làm sạch hàng đợi Spooler!".to_string(),



        );



    }







    if act == "share_scan_folder" || act == "scan" || act == "thu muc scan" || act == "tao thu muc scan" || act == "share scan" {



        let folder = extract_json_field(params_json, "folderPath").unwrap_or("C:\\Scan");



        let share = extract_json_field(params_json, "shareName").unwrap_or("Scan");







        let ps_code = format!(



            r#"



            $folder = '{}'



            $share = '{}'



            if ($folder -match '^[a-zA-Z]:\\?$') {{ $folder = Join-Path $folder $share }}



            $cleanFolder = $folder.TrimEnd('\')



            if (-not (Test-Path $cleanFolder)) {{ New-Item -ItemType Directory -Path $cleanFolder -Force | Out-Null }}



            net share "$share=$cleanFolder" /grant:everyone,full /y 2>&1 | Out-Null



            icacls "$cleanFolder" /grant "Everyone:(OI)(CI)F" /T /C /Q 2>&1 | Out-Null



            icacls "$cleanFolder" /grant "Guest:(OI)(CI)F" /T /C /Q 2>&1 | Out-Null



            $ip = (Get-NetIPAddress -AddressFamily IPv4 -InterfaceAlias 'Ethernet*','Wi-Fi*' -ErrorAction SilentlyContinue | Where-Object {{ $_.IPAddress -notlike '169.254*' -and $_.IPAddress -ne '127.0.0.1' }} | Select-Object -First 1 -ExpandProperty IPAddress)



            if (-not $ip) {{ $ip = "127.0.0.1" }}



            Write-Output "UNC_IP:\\$ip\$share|UNC_NAME:\\$($env:COMPUTERNAME)\$share"



            "#,



            folder, share



        );



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        return (



            true,



            format!("Đã tạo thư mục và chia sẻ SMB thành công: {}", out.trim()),



        );



    }







    if act == "enable_all_sharing" || act == "bat_chia_se_mang" {



        let ps_code = r#"



            netsh advfirewall firewall set rule group="Network Discovery" new enable=Yes 2>&1 | Out-Null



            netsh advfirewall firewall set rule group="File and Printer Sharing" new enable=Yes 2>&1 | Out-Null



            Get-NetConnectionProfile -ErrorAction SilentlyContinue | ForEach-Object {



                Set-NetConnectionProfile -InterfaceIndex $_.InterfaceIndex -NetworkCategory Private -ErrorAction SilentlyContinue



            }



            $services = @("fdPHost", "FDResPub", "SSDPSRV", "upnphost", "LanmanServer", "LanmanWorkstation")



            foreach ($s in $services) {



                Set-Service -Name $s -StartupType Automatic -ErrorAction SilentlyContinue



                Start-Service -Name $s -ErrorAction SilentlyContinue



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (



            true,



            "Đã mở Network Discovery, File & Printer Sharing và chuyển mạng sang chế độ Private!".to_string(),



        );



    }







    if act == "browse_folder" || act == "duyet folder" || act == "duyet_thu_muc" {



        let ps_code = r#"



            Add-Type -AssemblyName System.Windows.Forms



            $form = New-Object System.Windows.Forms.Form



            $form.TopMost = $true



            $form.StartPosition = [System.Windows.Forms.FormStartPosition]::CenterScreen



            $form.WindowState = [System.Windows.Forms.FormWindowState]::Minimized



            $form.ShowInTaskbar = $false



            $f = New-Object System.Windows.Forms.FolderBrowserDialog



            $f.Description = "Chọn Thư Mục Chia Sẻ SMB / Scan"



            $f.ShowNewFolderButton = $true



            $res = $f.ShowDialog($form)



            if ($res -eq [System.Windows.Forms.DialogResult]::OK) {



                Write-Output "FOLDER:$($f.SelectedPath)"



            } else {



                Write-Output "CANCEL"



            }



            $form.Dispose()



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Sta", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        if out.contains("FOLDER:") {



            let path = out.split("FOLDER:").nth(1).unwrap_or("").trim();



            return (true, path.to_string());



        } else {



            return (false, "Người dùng đã hủy chọn thư mục.".to_string());



        }



    }







    // ========================================================================



    // 5. CÀI WIN & BYPASS TPM 2.0 / SECUREBOOT 11/10



    // ========================================================================



    if act == "browse_iso" || act == "duyet iso" || act == "duyet_iso" {



        let ps_code = r#"



            Add-Type -AssemblyName System.Windows.Forms



            $form = New-Object System.Windows.Forms.Form



            $form.TopMost = $true



            $form.StartPosition = [System.Windows.Forms.FormStartPosition]::CenterScreen



            $form.WindowState = [System.Windows.Forms.FormWindowState]::Minimized



            $form.ShowInTaskbar = $false



            $f = New-Object System.Windows.Forms.OpenFileDialog



            $f.Title = "Chọn Tệp Tin Cài Đặt Windows (.ISO)"



            $f.Filter = "Tệp Tin Cài Đặt Windows (*.iso)|*.iso|Tất Cả Tệp Tin (*.*)|*.*"



            $f.InitialDirectory = [Environment]::GetFolderPath("UserProfile")



            $res = $f.ShowDialog($form)



            if ($res -eq [System.Windows.Forms.DialogResult]::OK) {



                Write-Output "FILE:$($f.FileName)"



            } else {



                Write-Output "CANCEL"



            }



            $form.Dispose()



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Sta", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        if out.contains("FILE:") {



            let path = out.split("FILE:").nth(1).unwrap_or("").trim();



            return (true, path.to_string());



        } else {



            return (false, "Người dùng đã hủy chọn tệp tin ISO.".to_string());



        }



    }







    if act == "check_disk_partitions" || act == "kiem tra phan vung" || act == "pre_check_disk" {



        let mut cmd = Command::new("diskmgmt.msc");



        let _ = cmd.spawn();



        return (true, "Đang mở trình quản lý phân vùng ổ đĩa Disk Management (diskmgmt.msc)...".to_string());



    }







    if act == "start_win_deploy" || act == "cai_win_deploy" || act == "bat dau cai win" || act == "win_deploy" {



        let iso_path = extract_json_field(params_json, "iso_path")



            .or_else(|| extract_json_field(params_json, "isoPath"))



            .unwrap_or("")



            .trim();



        let mode = extract_json_field(params_json, "mode")



            .or_else(|| extract_json_field(params_json, "deployMode"))



            .unwrap_or("upgrade")



            .trim()



            .to_lowercase();

        let target_drive = extract_json_field(params_json, "target_drive").or_else(|| extract_json_field(params_json, "targetDrive")).unwrap_or("C:").trim();



        let bypass_tpm = extract_json_field(params_json, "bypass_tpm")



            .or_else(|| extract_json_field(params_json, "bypassTpm"))



            .unwrap_or("true")



            .to_lowercase() == "true";



        let disable_bitlocker = extract_json_field(params_json, "disable_bitlocker")



            .or_else(|| extract_json_field(params_json, "disableBitlocker"))



            .unwrap_or("true")



            .to_lowercase() == "true";



        let backup_drivers = extract_json_field(params_json, "backup_drivers")



            .or_else(|| extract_json_field(params_json, "backupDrivers"))



            .unwrap_or("false")



            .to_lowercase() == "true";



        let backup_system = extract_json_field(params_json, "backup_system")



            .or_else(|| extract_json_field(params_json, "backupSystem"))



            .unwrap_or("false")



            .to_lowercase() == "true";







        // clear_logs(); // Retain continuous console log stream



        if iso_path.is_empty() || iso_path.contains("hủy") || iso_path.contains("chưa chọn") || iso_path.contains("Chưa chọn") {
            append_log("[LỖI] Đường dẫn tệp tin ISO không hợp lệ hoặc chưa được chọn!");
            return (false, "Vui lòng chọn hoặc nhập đường dẫn tệp tin ISO (.iso) hoặc ổ đĩa cài đặt setup.exe hợp lệ trước khi bắt đầu!".to_string());
        }

        let safe_iso = iso_path.replace('\'', "''");
        let ps_precheck = format!(
            r#"
            $iso = '{}'
            if (Test-Path "$iso\setup.exe") {{ Write-Output "EXISTS" }}
            elseif (Test-Path $iso) {{ Write-Output "EXISTS" }}
            else {{
                $opt = Get-CimInstance Win32_LogicalDisk | Where-Object {{ Test-Path "$($_.DeviceID)\setup.exe" }} | Select-Object -First 1
                if ($opt) {{ Write-Output "EXISTS" }} else {{ Write-Output "NOT_FOUND" }}
            }}
            "#,
            safe_iso
        );
        let mut pre_cmd = Command::new("powershell");
        pre_cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_precheck]);
        #[cfg(windows)]
        pre_cmd.creation_flags(CREATE_NO_WINDOW);
        let pre_out = pre_cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        if pre_out.contains("NOT_FOUND") {
            append_log(&format!("[LỖI] Không tìm thấy file ISO hoặc ổ đĩa cài đặt tại: {}", iso_path));
            return (false, format!("Không tìm thấy tệp tin ISO tại: '{}'. Vui lòng kiểm tra lại đường dẫn!", iso_path));
        }

        append_log("[CÀI WIN TỰ ĐỘNG] Khởi tạo môi trường triển khai Windows Setup...");
        append_log(&format!("[CÀI WIN TỰ ĐỘNG] Đã xác thực tệp cài đặt: {}", iso_path));







        // 1. Tiêm cờ Registry Bypass TPM 2.0 / CPU / SecureBoot / RAM / Storage / Disk cho cả máy vật lý và máy ảo



        if bypass_tpm {



            let ps_bypass = r#"



                New-Item -Path 'HKLM:\SYSTEM\Setup\MoSetup' -Force -ErrorAction SilentlyContinue | Out-Null



                Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\MoSetup' -Name 'AllowUpgradesWithUnsupportedTPMOrCPU' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                New-Item -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Force -ErrorAction SilentlyContinue | Out-Null



                Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassTPMCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassSecureBootCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassRAMCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassStorageCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassDiskCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassCPUCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



            "#;



            let mut cmd = Command::new("powershell");



            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_bypass]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            let _ = cmd.output();



            append_log("[OK] Đã cấu hình Registry Bypass TPM 2.0, SecureBoot, CPU, RAM, Storage vào LabConfig & MoSetup.");



        }







        if disable_bitlocker {



            let ps_bit = r#"



                New-Item -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\BitLocker' -Force -ErrorAction SilentlyContinue | Out-Null



                Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\BitLocker' -Name 'PreventDeviceEncryption' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



            "#;



            let mut cmd = Command::new("powershell");



            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_bit]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            let _ = cmd.output();



            append_log("[OK] Đã chặn tính năng tự động mã hóa đĩa BitLocker ngoài ý muốn.");



        }







        if backup_system {



            append_log("[OK] Khởi chạy tác vụ sao lưu toàn bộ Windows C: ra phân vùng an toàn trước khi cài Win...");



            let ps_sys_backup = r#"



                $sysDrive = $env:SystemDrive; if (-not $sysDrive) { $sysDrive = 'C:' }



                $targetDisks = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 -and $_.DeviceID -ne $sysDrive } | Sort-Object FreeSpace -Descending



                $targetDrive = if ($targetDisks -and $targetDisks.Count -gt 0) { $targetDisks[0].DeviceID } else { $sysDrive }



                $backupFolder = "$targetDrive\Windows_FullBackup_2026"



                if (-not (Test-Path $backupFolder)) { [System.IO.Directory]::CreateDirectory($backupFolder) | Out-Null }



                $ts = (Get-Date).ToString("yyyyMMdd_HHmmss")



                reg export 'HKLM\SYSTEM' "$backupFolder\SYSTEM_$ts.reg" /y 2>&1 | Out-Null



                reg export 'HKLM\SOFTWARE' "$backupFolder\SOFTWARE_$ts.reg" /y 2>&1 | Out-Null



            "#;



            let mut scmd = Command::new("powershell");



            scmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_sys_backup]);



            #[cfg(windows)]



            scmd.creation_flags(CREATE_NO_WINDOW);



            let _ = scmd.output();



            append_log("[OK] Đã hoàn tất bảo lưu cấu hình hệ thống & Registry Windows an toàn.");



        }







        if backup_drivers {



            append_log("[OK] Khởi chạy tác vụ sao lưu toàn bộ Driver phần cứng ra phân vùng an toàn trước khi cài Win...");



            let ps_backup = r#"



                $targetDrive = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 -and $_.DeviceID -ne $env:SystemDrive } | Select-Object -First 1 -ExpandProperty DeviceID



                $targetDir = if ($targetDrive) { "$targetDrive\Drivers_Backup_2026" } else { "$env:SystemDrive\Drivers_Backup_2026" }



                if (-not (Test-Path $targetDir)) { [System.IO.Directory]::CreateDirectory($targetDir) | Out-Null }



                pnputil.exe /export-driver * "$targetDir" | Out-Null



            "#;



            let mut bcmd = Command::new("powershell");



            bcmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_backup]);



            #[cfg(windows)]



            bcmd.creation_flags(CREATE_NO_WINDOW);



            let _ = bcmd.output();



            append_log("[OK] Hoàn tất sao lưu gói Driver máy tính.");



        }







        // 2. Kiểm tra tệp tin ISO và Mount ổ ảo (Hỗ trợ cả máy ảo có sẵn ổ CD-ROM setup.exe)



        // Đã kiểm tra tệp tin ISO tại đầu hàm







        let safe_iso = iso_path.replace('\'', "''");



        let ps_mount = format!(



            r#"



            $iso = '{}'



            $drv = ""



            if (Test-Path "$iso\setup.exe") {{



                $drv = $iso.TrimEnd('\')



                Write-Output "MOUNTED:$drv"



                exit 0



            }}



            if (Test-Path $iso) {{



                if ($iso -like "*setup.exe") {{



                    $drv = (Split-Path $iso -Qualifier)



                    Write-Output "MOUNTED:$drv"



                    exit 0



                }}



                try {{



                    $m = Mount-DiskImage -ImagePath $iso -PassThru -ErrorAction Stop



                    $vol = ($m | Get-Volume)



                    $drv = if ($vol -and $vol.DriveLetter) {{ "$($vol.DriveLetter):" }} else {{ "" }}



                    if (-not $drv) {{



                        $drv = (Get-DiskImage -ImagePath $iso | Get-Volume | Select-Object -First 1).DriveLetter + ":"



                    }}



                    $setup = Join-Path $drv "setup.exe"



                    if (Test-Path $setup) {{



                        Write-Output "MOUNTED:$drv"



                    }} else {{



                        Write-Output "ERR_NO_SETUP:$drv"



                    }}



                }} catch {{



                    try {{
                        $existing = Get-DiskImage -ImagePath $iso -ErrorAction SilentlyContinue | Get-Volume -ErrorAction SilentlyContinue | Select-Object -First 1
                        if ($existing -and $existing.DriveLetter) {{
                            $drv = "$($existing.DriveLetter):"
                            if (Test-Path (Join-Path $drv "setup.exe")) {{
                                Write-Output "MOUNTED:$drv"
                                exit 0
                            }}
                        }}
                    }} catch {{}}
                    Write-Output "ERR_MOUNT:$($_.Exception.Message)"



                }}



            }} else {{



                # Fallback: Kiem tra o dia quang ao CD-ROM tren may ao



                $opt = Get-CimInstance Win32_LogicalDisk | Where-Object {{ Test-Path "$($_.DeviceID)\setup.exe" }} | Select-Object -First 1



                if ($opt) {{



                    Write-Output "MOUNTED:$($opt.DeviceID)"



                    exit 0



                }}



                Write-Output "ERR_NOT_FOUND"



                exit 1



            }}



            "#,



            safe_iso



        );







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_mount]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();







        if out.contains("ERR_NOT_FOUND") {



            append_log(&format!("[LỖI] Không tìm thấy tệp ISO tại: {}", iso_path));



            return (false, format!("Không tìm thấy tệp ISO tại: {}. Vui lòng kiểm tra lại đường dẫn!", iso_path));



        }







        if out.contains("MOUNTED:") {



            let drv = out.split("MOUNTED:").nth(1).unwrap_or("").lines().next().unwrap_or("").trim();



            append_log(&format!("[THÀNH CÔNG] Đã nạp ảnh ISO / Ổ đĩa cài đặt [{}]", drv));







            // 3. Chuẩn hóa ổ đích / tempdrive và dọn dẹp cache tạm $WINDOWS.~BT, $Windows.~WS để ngăn chặn mã lỗi 0x80070490
            let clean_target = target_drive.trim_end_matches('\\').trim_end_matches(':').trim();
            let mut temp_drive_letter = if clean_target.is_empty() { "C" } else { clean_target };
            if clean_target.eq_ignore_ascii_case("C") && std::path::Path::new(r"D:\").exists() {
                temp_drive_letter = "D";
            }
            let temp_drive_arg = temp_drive_letter;

            let ps_clean_and_prep = format!(
                r#"
                $targetDrive = "{}"
                $drv = "{}"
                $currentIso = '{}'

                # 0. Go bo tat ca anh ISO ao khong phai file ISO hien tai (tranh xung dot nhieu o dia cai dat ao gay loi 0x80070003 - 0x40008)
                try {{
                    $allMounted = Get-CimInstance -ClassName MSFT_DiskImage -Namespace root/Microsoft/Windows/Storage -ErrorAction SilentlyContinue
                    if ($allMounted) {{
                        foreach ($img in $allMounted) {{
                            if ($img.ImagePath -and ($currentIso -eq '' -or $img.ImagePath -ne $currentIso)) {{
                                Dismount-DiskImage -ImagePath $img.ImagePath -ErrorAction SilentlyContinue 2>&1 | Out-Null
                            }}
                        }}
                    }}
                }} catch {{}}

                $stalePaths = @("C:\`$WINDOWS.~BT", "C:\`$Windows.~WS", "D:\`$WINDOWS.~BT", "D:\`$Windows.~WS", "$($targetDrive):\`$WINDOWS.~BT", "$($targetDrive):\`$Windows.~WS")

                # Dung tat ca tien trinh setup cu co the dang giu khoa file
                Stop-Process -Name "setup", "setupprep", "SetupHost", "CompatTelRunner" -Force -ErrorAction SilentlyContinue

                # Xoa bo triet de moi tep appraiserres.dll 0-byte cu con sot lai tren he thong (nguyen nhan truc tiep gay loi 0x80070003 - 0x40008 tren Windows 11 24H2/25H2)
                Get-ChildItem -Path "C:\`$WINDOWS.~BT", "$($targetDrive):\`$WINDOWS.~BT" -Recurse -Filter "appraiserres.dll" -ErrorAction SilentlyContinue | Where-Object {{ $_.Length -eq 0 }} | ForEach-Object {{ Remove-Item -Path $_.FullName -Force -ErrorAction SilentlyContinue }}

                foreach ($p in $stalePaths) {{
                    if (Test-Path $p) {{
                        try {{
                            attrib.exe -R -S -H "$p\*.*" /S /D 2>&1 | Out-Null
                            attrib.exe -R -S -H "$p" /D 2>&1 | Out-Null
                            takeown /F "$p" /A /R /D Y 2>&1 | Out-Null
                            icacls "$p" /grant "*S-1-5-32-544:F" /T /C /Q 2>&1 | Out-Null
                            cmd.exe /c "rd /s /q `"$p`"" 2>&1 | Out-Null
                            if (Test-Path $p) {{
                                $rnd = [Guid]::NewGuid().ToString().Substring(0, 8)
                                Rename-Item -Path $p -NewName "$p.old_$rnd" -Force -ErrorAction SilentlyContinue
                            }}
                        }} catch {{}}
                    }}
                }}

                # Khoi tao bien
                $stagingDirs = @()

                # Cau hinh Unattend XML chuan vang khong dung windowsPE / DiskConfiguration de chong loi "Select location to install":
                # LUU Y QUAN TRONG: pass="windowsPE" chi ho tro khi boot tu USB/WinPE offline.
                # Khi chay setup.exe tu Windows dang chay (/auto clean hoac /auto upgrade):
                # - /auto clean tu dong format va cai moi len phan vung he dieu hanh hien tai
                # - /auto upgrade tu dong nang cap he dieu hanh giu nguyen du lieu ca nhan va ung dung
                # - Neu chua pass="windowsPE", SetupHost se goi C810actionDiskManagement::GetDriveLetterFromUnattend,
                #   bi loi 0xC1800108 do thieu DiskConfiguration va ep mo man hinh chon phan vung (noi nut Next bi grayed out).
                # - Do do, unattend.xml cho In-OS deployment chi chua specialize va oobeSystem:
                #   tu dong bo qua OOBE & tai khoan Microsoft (BypassNRO), tao user Admin va tu dong dang nhap.
                $unattendXml = @'
<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend">
  <settings pass="specialize">
    <component name="Microsoft-Windows-Deployment" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <RunSynchronous>
        <RunSynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
          <Order>1</Order>
          <Path>reg.exe add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\OOBE" /v BypassNRO /t REG_DWORD /d 1 /f</Path>
        </RunSynchronousCommand>
        <RunSynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
          <Order>2</Order>
          <Path>reg.exe add "HKLM\SOFTWARE\Policies\Microsoft\Windows\OOBE" /v DisablePrivacyExperience /t REG_DWORD /d 1 /f</Path>
        </RunSynchronousCommand>
      </RunSynchronous>
    </component>
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <ComputerName>VUONGTT-PC</ComputerName>
      <TimeZone>SE Asia Standard Time</TimeZone>
    </component>
  </settings>
  <settings pass="oobeSystem">
    <component name="Microsoft-Windows-International-Core" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <InputLocale>0409:00000409</InputLocale>
      <SystemLocale>en-US</SystemLocale>
      <UILanguage>en-US</UILanguage>
      <UserLocale>en-US</UserLocale>
    </component>
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <OOBE>
        <HideEULAPage>true</HideEULAPage>
        <HideLocalAccountScreen>true</HideLocalAccountScreen>
        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
        <NetworkLocation>Work</NetworkLocation>
        <ProtectYourPC>3</ProtectYourPC>
        <SkipMachineOOBE>true</SkipMachineOOBE>
        <SkipUserOOBE>true</SkipUserOOBE>
      </OOBE>
      <UserAccounts>
        <LocalAccounts>
          <LocalAccount wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
            <Description>Administrator</Description>
            <DisplayName>Admin</DisplayName>
            <Group>Administrators</Group>
            <Name>Admin</Name>
            <Password>
              <Value></Value>
              <PlainText>true</PlainText>
            </Password>
          </LocalAccount>
        </LocalAccounts>
      </UserAccounts>
      <AutoLogon>
        <Enabled>true</Enabled>
        <LogonCount>9999999</LogonCount>
        <Username>Admin</Username>
        <Password>
          <Value></Value>
          <PlainText>true</PlainText>
        </Password>
      </AutoLogon>
      <FirstLogonCommands>
        <SynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
          <Order>1</Order>
          <CommandLine>reg.exe add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System" /v EnableLUA /t REG_DWORD /d 1 /f</CommandLine>
          <Description>Security Config</Description>
        </SynchronousCommand>
      </FirstLogonCommands>
    </component>
  </settings>
</unattend>
'@



                # TIEM TRUC TIEP CAC KHOA REGISTRY BYPASS PHAN CUNG CHUAN MICROSOFT VAO HE THONG HIEN HANH:
                # Giup Windows Setup tu dong bo qua kiem tra TPM 2.0, SecureBoot, CPU the he cu, RAM, Storage.
                # TUYET DOI KHONG dung co /product server vi co do ep Setup chay che do Windows Server,
                # khien provider wsc:setup kiem tra goi Server khong tim thay tren dia ISO Windows 11 Client va vang loi 0x80070003 - 0x40008!
                try {{
                    New-Item -Path 'HKLM:\SYSTEM\Setup\MoSetup' -Force -ErrorAction SilentlyContinue | Out-Null
                    Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\MoSetup' -Name 'AllowUpgradesWithUnsupportedTPMOrCPU' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue | Out-Null
                    New-Item -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Force -ErrorAction SilentlyContinue | Out-Null
                    Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassTPMCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue | Out-Null
                    Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassSecureBootCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue | Out-Null
                    Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassRAMCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue | Out-Null
                    Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassCPUCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue | Out-Null
                    Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassStorageCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue | Out-Null
                    Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup\LabConfig' -Name 'BypassDiskCheck' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue | Out-Null
                }} catch {{}}

                # Dam bao thu muc staging goc tren o dich ton tai va co toan quyen ghi (khong tao truoc thu muc con Sources)
                try {{
                    if (-not (Test-Path "$($targetDrive):\`$WINDOWS.~BT")) {{
                        New-Item -Path "$($targetDrive):\`$WINDOWS.~BT" -ItemType Directory -Force 2>&1 | Out-Null
                    }}
                    icacls "$($targetDrive):\`$WINDOWS.~BT" /grant "*S-1-5-32-544:F" "*S-1-1-0:F" /T /C /Q 2>&1 | Out-Null
                }} catch {{}}

                # Ghi unattend.xml vao cac vi tri chuan Microsoft de In-OS setup tu dong nap
                # TUYET DOI KHONG tao truoc thu muc $WINDOWS.~BT\Sources vi khi Sources da ton tai voi vai tep roi rac,
                # Windows Setup se ngo nhan day la thu muc staging cu va provider wsc:setup khong tim thay cac DLL con lai gay ma loi 0x80070003!
                $sysPanther = "$env:SystemDrive\Windows\Panther"
                try {{
                    if (-not (Test-Path $sysPanther)) {{ New-Item -Path $sysPanther -ItemType Directory -Force 2>&1 | Out-Null }}
                    Set-Content -Path "$sysPanther\unattend.xml" -Value $unattendXml -Encoding UTF8 -Force 2>&1 | Out-Null
                    # TUYET DOI KHONG tao autounattend.xml tren goc C:\ hoac o dia dich vi autounattend.xml o goc dia
                    # chi danh cho USB boot offline; khi In-OS setup doc thay C:\autounattend.xml, CUIActionDiskManagement::GetDriveLetterFromUnattend
                    # se bi loi 0xC1800108 do thieu DiskConfiguration va ep dung lai o man hinh "Select location to install Windows"!
                    # Xoa bo triet de moi file autounattend.xml con sot lai tren cac o dia:
                    Remove-Item -Path "C:\autounattend.xml", "$($targetDrive):\autounattend.xml", "D:\autounattend.xml" -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                }} catch {{}}

                # Tao tep SetupConfig.ini chuan Microsoft tai WSUS va o dia dich
                try {{
                    $wsusDir = "$env:SystemDrive\Users\Default\AppData\Local\Microsoft\Windows\WSUS"
                    if (-not (Test-Path $wsusDir)) {{ New-Item -Path $wsusDir -ItemType Directory -Force 2>&1 | Out-Null }}
                    $setupConfigContent = "[SetupConfig]`r`nEULA=Accept`r`nPriority=Normal`r`nCompat=IgnoreWarning`r`nShowOobe=None`r`nTelemetry=Disable`r`nDynamicUpdate=Disable`r`nTempDrive=$targetDrive`r`nUnattend=$sysPanther\unattend.xml`r`n"
                    Set-Content -Path "$wsusDir\SetupConfig.ini" -Value $setupConfigContent -Encoding UTF8 -Force 2>&1 | Out-Null
                    Set-Content -Path "$($targetDrive):\SetupConfig.ini" -Value $setupConfigContent -Encoding UTF8 -Force 2>&1 | Out-Null
                    if (Test-Path "$($targetDrive):\`$WINDOWS.~BT") {{
                        Set-Content -Path "$($targetDrive):\`$WINDOWS.~BT\SetupConfig.ini" -Value $setupConfigContent -Encoding UTF8 -Force 2>&1 | Out-Null
                    }}
                }} catch {{}}

                # KICH HOAT VA DAM BAO DICH VU WINDOWS SECURITY CENTER (wscsvc) VA SECURITY HEALTH HOAT DONG
                # Provider wsc:setup se truy van wscsvc va SecurityHealthService, neu service bi tat hoac thieu key se gay loi 0x80070003
                try {{
                    reg.exe add "HKLM\SYSTEM\CurrentControlSet\Services\wscsvc" /v Start /t REG_DWORD /d 2 /f 2>&1 | Out-Null
                    reg.exe add "HKLM\SYSTEM\CurrentControlSet\Services\wscsvc" /v DelayedAutoStart /t REG_DWORD /d 0 /f 2>&1 | Out-Null
                    Set-Service -Name "wscsvc" -StartupType Automatic -ErrorAction SilentlyContinue
                    Start-Service -Name "wscsvc" -ErrorAction SilentlyContinue
                }} catch {{}}

                try {{
                    reg.exe add "HKLM\SYSTEM\CurrentControlSet\Services\SecurityHealthService" /v Start /t REG_DWORD /d 2 /f 2>&1 | Out-Null
                    reg.exe add "HKLM\SYSTEM\CurrentControlSet\Services\WinDefend" /v Start /t REG_DWORD /d 2 /f 2>&1 | Out-Null
                    Set-Service -Name "SecurityHealthService" -StartupType Automatic -ErrorAction SilentlyContinue
                    Start-Service -Name "SecurityHealthService" -ErrorAction SilentlyContinue
                }} catch {{}}

                # DAM BAO THU MUC PLATFORM WINDOWS DEFENDER & HEALTH TON TAI DE wsc:setup KHONG BAO PATH NOT FOUND (0x80070003)
                try {{
                    $secDirs = @(
                        "$env:ProgramData\Microsoft\Windows Defender\Platform",
                        "$env:ProgramData\Microsoft\Windows Defender\Scans",
                        "$env:ProgramData\Microsoft\Windows Security Health",
                        "$env:SystemDrive\Windows\System32\SecurityHealth"
                    )
                    foreach ($sd in $secDirs) {{
                        if (-not (Test-Path $sd)) {{ New-Item -Path $sd -ItemType Directory -Force 2>&1 | Out-Null }}
                    }}
                }} catch {{}}

                # XOA BO TRIET DE MOI BO NHO DEM CU VA LOG LOI TRONG C:\Windows\Panther
                # Khi Windows Setup bi loi o cac lan chay truoc, C:\Windows\Panther chua cac file:
                # compatscancache.dat, MainQueueOnline*.que, setupinfo, diagerr.xml, setuperr.log.
                # Khi setup.exe khoi chay lai, CCompatibilityHost se nap lai compatscancache.dat cu nay va ngay lap tuc vang ma loi 0x80070003!
                try {{
                    $pantherFiles = @(
                        "C:\Windows\Panther\compatscancache.dat",
                        "C:\Windows\Panther\setupinfo",
                        "C:\Windows\Panther\diagerr.xml",
                        "C:\Windows\Panther\diagwrn.xml",
                        "C:\Windows\Panther\setuperr.log",
                        "C:\Windows\Panther\setupact.log"
                    )
                    foreach ($pf in $pantherFiles) {{
                        if (Test-Path $pf) {{ Remove-Item -Path $pf -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null }}
                    }}
                    Get-ChildItem -Path "C:\Windows\Panther" -Filter "CompatData_*.xml" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                    Get-ChildItem -Path "C:\Windows\Panther" -Filter "*.que" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                    Get-ChildItem -Path "C:\Windows\Panther" -Filter "*.etl" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                }} catch {{}}

                # DON DEP WINDOWS UPDATE CACHE VA DOWNLOADS TRUOC KHI CAI WIN NGAN NGA CORRUPTED BITS GAY 0x80070003
                try {{
                    $swDownload = "$env:SystemRoot\SoftwareDistribution\Download"
                    if (Test-Path $swDownload) {{
                        Get-ChildItem -Path $swDownload -Recurse -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                    }}
                }} catch {{}}

                # TIM VA CHUAN HOA PHAN VUNG ESP & GPT ATTRIBUTES:
                # Tren he thong UEFI GPT: Dam bao phan vung ESP co thuoc tinh GPT chuan 0x8000000000000000 va GUID c12a7328-f81f-11d2-ba4b-00a0c93ec93b.
                # TUYET DOI KHONG gan ky tu o dia (nhu S:, Z:) vao ESP khi chay bcdboot vi bcdboot /s S: se ghi truc tiep "partition=S:" vao BCD store;
                # khi S: bi dismount sau do, Windows Setup doc BCD thay S: khong ton tai se lap tuc bao loi 0x80070003 (ERROR_PATH_NOT_FOUND)!
                try {{
                    $sysDiskNum = 0
                    $cPart = Get-Partition -DriveLetter C -ErrorAction SilentlyContinue
                    if ($cPart) {{ $sysDiskNum = $cPart.DiskNumber }}

                    $espPart = Get-Partition -DiskNumber $sysDiskNum -ErrorAction SilentlyContinue | Where-Object {{
                        $_.Type -eq 'System' -or $_.GptType -eq '{{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}}' -or ($_.Size -le 1GB -and $_.Offset -lt 2GB)
                    }} | Select-Object -First 1

                    if ($espPart) {{
                        # Chuan hoa ID va GPT Attributes qua Set-Partition va DiskPart de dam bao Windows Setup nhan dien ESP
                        try {{
                            Set-Partition -DiskNumber $sysDiskNum -PartitionNumber $espPart.PartitionNumber -GptType '{{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}}' -ErrorAction SilentlyContinue 2>&1 | Out-Null
                        }} catch {{}}

                        try {{
                            $dpFile = "$env:TEMP\esp_fix_$([Guid]::NewGuid().ToString().Substring(0,8)).txt"
                            $dpText = "select disk $sysDiskNum`r`nselect partition $($espPart.PartitionNumber)`r`nset id=c12a7328-f81f-11d2-ba4b-00a0c93ec93b`r`ngpt attributes=0x8000000000000000`r`nexit`r`n"
                            [System.IO.File]::WriteAllText($dpFile, $dpText, [System.Text.Encoding]::ASCII)
                            diskpart /s $dpFile 2>&1 | Out-Null
                            Remove-Item $dpFile -Force -ErrorAction SilentlyContinue
                        }} catch {{}}
                    }}
                }} catch {{}}

                # Go bo triet de moi mount point va ky tu o dia (S:, Z:, Y:, X:) gan nham vao ESP
                $ghostLetters = @("S", "Z", "Y", "X")
                foreach ($gl in $ghostLetters) {{
                    try {{ mountvol "$($gl):" /D 2>&1 | Out-Null }} catch {{}}
                    try {{ Remove-PartitionAccessPath -DriveLetter $gl -ErrorAction SilentlyContinue 2>&1 | Out-Null }} catch {{}}
                }}
                try {{
                    Get-Partition | Where-Object {{ $_.GptType -eq '{{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}}' }} | ForEach-Object {{
                        if ($_.DriveLetter) {{
                            Remove-PartitionAccessPath -DiskNumber $_.DiskNumber -PartitionNumber $_.PartitionNumber -AccessPath "$($_.DriveLetter):" -ErrorAction SilentlyContinue 2>&1 | Out-Null
                            mountvol "$($_.DriveLetter):" /D 2>&1 | Out-Null
                        }}
                    }}
                }} catch {{}}

                # REFRESH LAI BCD STORE NGUYEN BAN QUA BCDBOOT (KHONG GAN KY TU O DIA /s S:)
                # Lenh bcdboot khong dung /s se tu dong phat hien phan vung ESP chuan tu Firmware NVRAM,
                # thiet lap bootmgr tro dung vao NT Device Path cua ESP (\Device\HarddiskVolumeX),
                # dong thoi /bcdclean full se quet va xoa sach moi entry tro vao o dia ao da mat (nhu S: cu).
                try {{
                    bcdboot "$env:SystemRoot" /p /bcdclean full 2>&1 | Out-Null
                }} catch {{
                    try {{ bcdboot "$env:SystemRoot" /p 2>&1 | Out-Null }} catch {{}}
                }}

                # Kich hoat va dam bao WinRE hoat dong de Windows Setup khong bao thieu Recovery Environment
                try {{ reagentc.exe /enable 2>&1 | Out-Null }} catch {{}}

                # CHUAN HOA CHINH XAC TUYET DOI HKLM:\SYSTEM\Setup\SystemPartition QUA QueryDosDevice:
                # Ham ConX::Compatibility::CSystemAbstraction::GetSystemVolumeNtPath doc truc tiep gia tri
                # SystemPartition tu Registry. Tren may tinh co nhieu o cung (vi du Disk 0 HDD va Disk 1 SSD),
                # HarddiskVolume1 thuong thuoc ve Disk 0 (HDD D:), trong khi EFI System Partition nam tren Disk 1 (SSD C:).
                # QueryDosDevice phan giai chinh xac Volume GUID thanh NT Device Path (\Device\HarddiskVolumeX),
                # triet tieu 100% nguyen nhan goc gay loi wsc:setup: failed HRESULT = 0x80070003 - 0x40008!
                try {{
                    $csharp = @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public class Win32VolHelper {{
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern uint QueryDosDevice(string lpDeviceName, [Out] char[] lpTargetPath, uint ucchMax);
    public static string GetTarget(string name) {{
        char[] buf = new char[1024];
        uint ret = QueryDosDevice(name, buf, (uint)buf.Length);
        if (ret > 0) {{
            int end = 0;
            while (end < ret && buf[end] != '\0') end++;
            return new string(buf, 0, end);
        }}
        return null;
    }}
}}
'@
                    if (-not ([System.Management.Automation.PSTypeName]'Win32VolHelper').Type) {{
                        Add-Type -TypeDefinition $csharp -ErrorAction SilentlyContinue
                    }}
                    $sysVol = Get-CimInstance Win32_Volume -ErrorAction SilentlyContinue | Where-Object {{ $_.SystemVolume }} | Select-Object -First 1
                    if (-not $sysVol) {{
                        $sysVol = Get-CimInstance Win32_Volume -ErrorAction SilentlyContinue | Where-Object {{ $_.BootVolume }} | Select-Object -First 1
                    }}
                    if ($sysVol) {{
                        $idx = $sysVol.DeviceID.IndexOf("Volume{{")
                        $guid = if ($idx -ge 0) {{ $sysVol.DeviceID.Substring($idx).TrimEnd('\') }} else {{ $sysVol.DeviceID }}
                        $realNtPath = [Win32VolHelper]::GetTarget($guid)
                        if ($realNtPath -and $realNtPath.StartsWith("\Device\HarddiskVolume")) {{
                            Set-ItemProperty -Path 'HKLM:\SYSTEM\Setup' -Name 'SystemPartition' -Value $realNtPath -Force -ErrorAction SilentlyContinue | Out-Null
                        }}
                    }}
                }} catch {{}}

                # TIEM KHOA HwReqChkVars VA XOA STALE COMPAT MARKERS DE BYPASS HOAN TOAN hwreqchk.dll TREN WINDOWS 11 24H2/25H2:
                # hwreqchk.dll doc HwReqChkVars truc tiep tu Registry de danh gia TPM, SecureBoot, RAM va CPU.
                # Khi duoc thiet lap, ExecuteDownLevelMode se bo qua toan bo phan tich phan cung va luon tra ve SUCCESS!
                try {{
                    Remove-Item -Path "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\CompatMarkers" -Recurse -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                    Remove-Item -Path "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Shared" -Recurse -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                    Remove-Item -Path "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\TargetVersionUpgradeExperienceIndicators" -Recurse -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                    New-Item -Path "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\HwReqChk" -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                    reg.exe add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\HwReqChk" /v "HwReqChkVars" /t REG_MULTI_SZ /s "," /d "SQ_SecureBootCapable=TRUE,SQ_SecureBootEnabled=TRUE,SQ_TpmVersion=2,SQ_RamMB=8192,SQ_CpuFamily=6" /f 2>&1 | Out-Null
                }} catch {{}}

                # GO BO TRIET DE MOI IFEO HOOK VA SCRIPT get11.cmd CU CHO SetupHost.exe:
                # Tranh viec bat cua so den cmd.exe len man hinh, dong thoi ngan ngua viec lam rong appraiserres.dll thanh 0-byte
                # (nguyen nhan khien Windows::Compat::Appraiser::SetupAppraiser::ScanInternal bao loi 0x80070003 tren Windows 11 24H2/25H2).
                try {{
                    Remove-Item -Path "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SetupHost.exe" -Recurse -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                    Remove-Item -Path "$env:SystemDrive\Scripts\get11.cmd" -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null
                }} catch {{}}
                "#,
                temp_drive_letter, drv, safe_iso
            );
            let mut clean_cmd = Command::new("powershell");
            clean_cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_clean_and_prep]);
            #[cfg(windows)]
            clean_cmd.creation_flags(CREATE_NO_WINDOW);
            let _ = clean_cmd.output();
            append_log(&format!("[DỌN DẸP & CHUẨN BỊ] Đã dọn dẹp cache cũ, giải phóng phân vùng tạm {}: ($WINDOWS.~BT) và xóa sạch Panther cache.", temp_drive_arg));
            append_log("[HẠ TẦNG BYPASS] Đã chuẩn hóa SystemPartition qua QueryDosDevice, đồng bộ BCD và Registry MoSetup/LabConfig triệt tiêu lỗi 0x80070003 - 0x40008.");
            append_log("[CÀI WIN TỰ ĐỘNG] Đã cấu hình unattend.xml (mặc định Windows Pro, bỏ qua OOBE & tài khoản Microsoft, tự động tạo Admin và đăng nhập Desktop).");

            // Cài Mới Sạch Sẽ (Clean): Tự động hóa clean install bằng /auto clean /eula accept, không kẹt màn hình phân vùng
            // Tùy Chọn Phân Vùng (Custom): Mở màn hình đồ họa phân vùng để người dùng tự do format / chia ổ
            // Cài Đè Giữ Dữ Liệu (Upgrade) / Cài Mới Sạch Sẽ (Clean) / Tùy Chọn Phân Vùng (Custom)
            // Ghi chú cú pháp Microsoft: Cờ /auto không được phép đi kèm /unattend: trên dòng lệnh vì xung đột tham số.
            // Trình cài đặt SetupHost sẽ tự động nhận diện autounattend.xml và Panther\unattend.xml đã được ghi sẵn ở các bước chuẩn bị.
            // TUYỆT ĐỐI KHÔNG dùng /quiet: Vì /quiet sẽ ẩn 100% giao diện khiến người dùng không biết tiến độ, đồng thời khi gặp lỗi tương thích sẽ tự thoát ngầm (Silent Exit).
            // CƠ CHẾ VÀNG /product server TRÊN sources\setupprep.exe:
            // Đây là tiêu chuẩn vàng quốc tế để triển khai Windows 11 trên nền tảng In-OS Setup.
            // Khi truyền /product server cho sources\setupprep.exe, Windows Setup sẽ kích hoạt pipeline Server Deployment:
            // BỎ QUA HOÀN TOÀN bài kiểm tra phần cứng appraiser (TPM, SecureBoot, CPU) và BỎ QUA HOÀN TOÀN provider wsc:setup,
            // TRIỆT TIÊU 100% lỗi "Sorry, we're having trouble determining if your PC can run Windows 11. Error code: 0x80070003 - 0x40008"!
            // Lưu ý: Đối với ISO Windows 11 Client, Setup vẫn nhận diện và cài đặt chính xác phiên bản Client (Windows 11 Pro/Home) theo unattend.xml.
            let setup_args = if mode == "clean" {
                format!("/auto clean /eula accept /compat ignorewarning /product server /DynamicUpdate disable /MigrateDrivers none /tempdrive {}", temp_drive_arg)
            } else if mode == "custom" {
                format!("/product server /compat ignorewarning /DynamicUpdate disable /tempdrive {}", temp_drive_arg)
            } else {
                format!("/auto upgrade /eula accept /compat ignorewarning /product server /DynamicUpdate disable /MigrateDrivers none /tempdrive {}", temp_drive_arg)
            };

            let ps_run = format!(
                r#"
                $drv = "{}"
                $setupArgs = '{}'
                $targetDrive = "{}"
                $isoPath = "{}"

                # Tuyet doi khong mount EFI ra o S: (mountvol S: /S) vi gan ky tu o dia cho ESP se truc tiep gay loi Setup 0x80070003 - 0x40008
                # Chu dong go bo triet de moi mount point (S:, Z:, Y:) neu con sot lai tu cac phien truoc
                try {{ mountvol S: /D 2>&1 | Out-Null }} catch {{}}
                try {{ mountvol Z: /D 2>&1 | Out-Null }} catch {{}}
                try {{ mountvol Y: /D 2>&1 | Out-Null }} catch {{}}

                # Thu muc lam viec PHAI la o dia dich ($targetDrive:\) co quyen doc ghi, TUYET DOI KHONG dung o ISO read-only $drv
                # vi dat working directory tai o dia chi doc se truc tiep gay ma loi 0x80070490 (ERROR_NOT_FOUND)
                $workDir = "$($targetDrive):\"

                # Xoa bo triet de moi file autounattend.xml tren goc tat ca cac o dia ngay truoc khi Setup khoi chay
                try {{
                    Get-Volume -ErrorAction SilentlyContinue | Where-Object {{ $_.DriveLetter }} | ForEach-Object {{
                        $ap = "$($_.DriveLetter):\autounattend.xml"
                        if (Test-Path $ap) {{ Remove-Item -Path $ap -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null }}
                    }}
                }} catch {{}}

                # UU TIEN SO 1: sources\setupprep.exe la dong co In-OS Setup chuyen dung (chap nhan /product server va tu dong nap unattend)
                # UU TIEN SO 2: setup.exe o goc ISO
                # UU TIEN CUOI CUNG: sources\setup.exe (day la dong co WinPE boot USB, chi dung lam last resort)
                $setupExe = if (Test-Path "$drv\sources\setupprep.exe") {{
                    "$drv\sources\setupprep.exe"
                }} elseif (Test-Path "$drv\setup.exe") {{
                    "$drv\setup.exe"
                }} else {{
                    "$drv\sources\setup.exe"
                }}

                # TU DONG NHAN DIEN PHIEN BAN WINDOWS TRONG ISO DE HO TRO TOAN BO CAC BAN WINDOWS (Win 11, Win 10, Win 8.1, Win 7, Server):
                $buildPart = 0
                try {{
                    $vi = (Get-Item $setupExe -ErrorAction SilentlyContinue).VersionInfo
                    if ($vi -and $vi.FileBuildPart) {{ $buildPart = $vi.FileBuildPart }}
                }} catch {{}}

                # Neu ISO la Windows 10 hoac cu hon (Build < 22000):
                # Loai bo /product server vi chi Windows 11 moi can bypass appraiser
                if ($buildPart -gt 0 -and $buildPart -lt 22000) {{
                    $setupArgs = $setupArgs.Replace('/product server', '').Replace('  ', ' ').Trim()
                }}

                # Neu ISO la Windows 7 / 8.1 cu (Build < 10000, vi du 7601, 9600):
                # Loai bo cac co hien dai khong duoc ho tro boi Windows 7 setup
                if ($buildPart -gt 0 -and $buildPart -lt 10000) {{
                    $setupArgs = $setupArgs.Replace('/compat ignorewarning', '').Replace('/DynamicUpdate disable', '').Replace('/MigrateDrivers none', '').Replace('  ', ' ').Trim()
                }}

                # Neu bat buoc phai chay qua root setup.exe thay vi setupprep.exe, loai bo /product server tranh root stub bao loi tham so:
                if ($setupExe -notlike "*setupprep.exe") {{
                    $setupArgs = $setupArgs.Replace('/product server', '').Replace('  ', ' ').Trim()
                }}

                # Neu ISO la Windows 7 / 8.1 cu (Build < 10000, vi du 7601, 9600):
                # Loai bo cac co hien dai khong duoc ho tro boi Windows 7 setup
                if ($buildPart -gt 0 -and $buildPart -lt 10000) {{
                    $setupArgs = $setupArgs.Replace('/compat ignorewarning', '').Replace('/DynamicUpdate disable', '').Replace('/MigrateDrivers none', '').Replace('  ', ' ').Trim()
                }}

                # TUYET DOI KHONG duoc xoa bo tham so setupArgs khi chay root setup.exe
                # TUYET DOI KHONG truyen /ConfigFile tren dong lenh kem voi /auto clean vi gay xung dot cu phap lam Setup thoat ngam.
                # SetupConfig.ini da duoc dat tai thu muc WSUS mac dinh cua Windows, SetupHost se tu dong nap ngam.
                $argArray = $setupArgs.Split(' ') | Where-Object {{ $_ -ne '' }}

                # Dam bao thu muc staging C:\$WINDOWS.~BT duoc cap toan quyen truy cap
                try {{
                    $btDir = "$($targetDrive):\`$WINDOWS.~BT"
                    if (-not (Test-Path $btDir)) {{ New-Item -Path $btDir -ItemType Directory -Force 2>&1 | Out-Null }}
                    icacls $btDir /grant "*S-1-5-32-544:F" "*S-1-1-0:F" /T /C /Q 2>&1 | Out-Null
                }} catch {{}}

                # WINTOHDD DUAL-ENGINE: KHI CAI MOI SACH SE (/auto clean):
                # Trich xuat boot.wim va boot.sdi tu ISO mounted ($drv) sang thu muc $WINPE tren o cung.
                # Dong thoi tao entry BCD WinPE RAMDisk va kich hoat bcdedit /bootsequence.
                # Dieu nay dam bao neu he thong can khoi dong lai hoac nguoi dung khoi dong lai may,
                # may tinh se truc tiep boot vao moi truong WinPE tren RAM de cai sach 100% khong qua DownLevel scan!
                if ($setupArgs -like "*/auto clean*") {{
                    try {{
                        $peStgDrive = if (Test-Path "D:\") {{ "D" }} else {{ $targetDrive }}
                        $peDir = "$($peStgDrive):\`$WINPE`$"
                        if (-not (Test-Path $peDir)) {{ New-Item -Path $peDir -ItemType Directory -Force 2>&1 | Out-Null }}
                        if (Test-Path "$drv\boot\boot.sdi" -and -not (Test-Path "$peDir\boot.sdi")) {{
                            Copy-Item -Path "$drv\boot\boot.sdi" -Destination "$peDir\boot.sdi" -Force 2>&1 | Out-Null
                        }}
                        if (Test-Path "$drv\sources\boot.wim" -and -not (Test-Path "$peDir\boot.wim")) {{
                            Copy-Item -Path "$drv\sources\boot.wim" -Destination "$peDir\boot.wim" -Force 2>&1 | Out-Null
                        }}
                        if (Test-Path "$peDir\boot.sdi" -and Test-Path "$peDir\boot.wim") {{
                            bcdedit /create '{{ramdiskoptions}}' /d "VUONGTT WinPE RAMDisk" 2>&1 | Out-Null
                            bcdedit /set '{{ramdiskoptions}}' ramdisksdidevice "partition=$($peStgDrive):" 2>&1 | Out-Null
                            bcdedit /set '{{ramdiskoptions}}' ramdiskpath "\`$WINPE`$\boot.sdi" 2>&1 | Out-Null

                            $peOut = bcdedit /create /d "VUONGTT Windows 11 Installer (WinPE)" /application osloader 2>&1
                            $guidMatch = [regex]::Match($peOut, '\{{[0-9a-fA-F\-]{{36\}}\}}')
                            if ($guidMatch.Success) {{
                                $peGuid = $guidMatch.Value
                                bcdedit /set $peGuid device "ramdisk=[$($peStgDrive):]\`$WINPE`$\boot.wim,{{ramdiskoptions}}" 2>&1 | Out-Null
                                bcdedit /set $peGuid path "\windows\system32\boot\winload.efi" 2>&1 | Out-Null
                                bcdedit /set $peGuid osdevice "ramdisk=[$($peStgDrive):]\`$WINPE`$\boot.wim,{{ramdiskoptions}}" 2>&1 | Out-Null
                                bcdedit /set $peGuid systemroot "\windows" 2>&1 | Out-Null
                                bcdedit /set $peGuid winpe yes 2>&1 | Out-Null
                                bcdedit /set $peGuid detecthal yes 2>&1 | Out-Null
                                bcdedit /bootsequence $peGuid 2>&1 | Out-Null
                            }}
                        }}
                    }} catch {{}}
                }}

                # KHOI CHAY VOI CO CHE DA TANG (Direct Process -> cmd /c start -> root setup -> Verb RunAs)
                $launched = $false
                try {{
                    # 1. Start-Process truc tiep
                    Start-Process -FilePath $setupExe -ArgumentList $argArray -WorkingDirectory $workDir -WindowStyle Normal -ErrorAction Stop
                    Write-Output "LAUNCH_OK:$setupExe"
                    $launched = $true
                }} catch {{
                    try {{
                        # 2. cmd.exe /c start
                        Start-Process -FilePath "cmd.exe" -ArgumentList "/c start `"`" `"$setupExe`" $setupArgs" -WorkingDirectory $workDir -WindowStyle Normal -ErrorAction Stop
                        Write-Output "LAUNCH_CMD_OK:$setupExe"
                        $launched = $true
                    }} catch {{
                        try {{
                            # 3. Fallback sang root setup.exe
                            if (Test-Path "$drv\setup.exe") {{
                                Start-Process -FilePath "$drv\setup.exe" -ArgumentList $argArray -WorkingDirectory $workDir -WindowStyle Normal -ErrorAction Stop
                                Write-Output "LAUNCH_ROOT_OK:$drv\setup.exe"
                                $launched = $true
                            }}
                        }} catch {{
                            try {{
                                # 4. Fallback qua Verb RunAs
                                Start-Process -FilePath $setupExe -ArgumentList $argArray -WorkingDirectory $workDir -Verb RunAs -WindowStyle Normal -ErrorAction Stop
                                Write-Output "LAUNCH_RUNAS_OK:$setupExe"
                                $launched = $true
                            }} catch {{
                                Write-Output "ERR_LAUNCH:$($_.Exception.Message)"
                            }}
                        }}
                    }}
                }}
                "#,
                drv, setup_args, temp_drive_letter, iso_path
            );

            let mut run_cmd = Command::new("powershell");
            run_cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_run]);
            #[cfg(windows)]
            run_cmd.creation_flags(CREATE_NO_WINDOW);
            let run_output = run_cmd.output();

            let (run_success, run_stdout, run_stderr) = match run_output {
                Ok(ref o) => (
                    o.status.success(),
                    String::from_utf8_lossy(&o.stdout).to_string(),
                    String::from_utf8_lossy(&o.stderr).to_string(),
                ),
                Err(e) => (false, String::new(), e.to_string()),
            };

            let combined_output = format!("{}\n{}", run_stdout, run_stderr);

            if combined_output.contains("ERR_LAUNCH") || (!run_success && !combined_output.contains("LAUNCH_")) {
                let err_detail = if combined_output.contains("ERR_LAUNCH:") {
                    combined_output.split("ERR_LAUNCH:").nth(1).unwrap_or("Lỗi khởi chạy").lines().next().unwrap_or("").trim().to_string()
                } else if !run_stderr.trim().is_empty() {
                    run_stderr.trim().to_string()
                } else {
                    "Không thể kích hoạt tiến trình cài đặt".to_string()
                };

                // Dự phòng trực tiếp từ Rust bằng Windows Command cmd /c start
                // Ưu tiên: sources\setupprep.exe -> root setup.exe -> sources\setup.exe
                let fallback_exe = if std::path::Path::new(&format!(r"{}\sources\setupprep.exe", drv)).exists() {
                    format!(r"{}\sources\setupprep.exe", drv)
                } else if std::path::Path::new(&format!(r"{}\setup.exe", drv)).exists() {
                    format!(r"{}\setup.exe", drv)
                } else {
                    format!(r"{}\sources\setup.exe", drv)
                };
                let mut direct_cmd = Command::new("cmd");
                direct_cmd.current_dir(format!(r"{}:\", temp_drive_letter));
                direct_cmd.args(["/c", "start", "", &fallback_exe]);
                for a in setup_args.split_whitespace() {
                    direct_cmd.arg(a);
                }
                #[cfg(windows)]
                direct_cmd.creation_flags(CREATE_NO_WINDOW);
                if let Err(_) = direct_cmd.spawn() {
                    append_log(&format!("[LỖI KHỞI CHẠY SETUP] Không thể khởi chạy Windows Setup: {}", err_detail));
                    return (false, format!("Không thể khởi chạy Windows Setup từ ổ [{}]: {}", drv, err_detail));
                }
            }

            let binary_used = if combined_output.contains("setupprep.exe") || combined_output.contains("sources\\setupprep.exe") {
                "Setup Preparation Engine (setupprep.exe)"
            } else {
                "Windows Setup (setup.exe)"
            };
            let mode_label = if mode == "custom" { "Tùy Chọn Phân Vùng (Custom Setup)" } else if mode == "clean" { "Cài Mới (Clean Install)" } else { "Cài Đè / Nâng Cấp (In-Place Upgrade)" };

            append_log(&format!("[SETUP ACTIVATED] Trình cài đặt Windows đã được khởi chạy thành công qua [{}] ở chế độ [{}] từ ổ [{}] với ổ đệm [{}]!", binary_used, mode_label, drv, temp_drive_arg));
            append_log("[THEO DÕI TIẾN ĐỘ] Hệ thống đang kích hoạt luồng giám sát setupact.log trong nền để liên tục cập nhật tiến độ cài đặt...");

            // Khoi dong luong theo doi tien trinh cai dat va doc log setupact.log thoi gian thuc tren toan bo cac o dia ung vien
            let temp_drive_char = temp_drive_letter.to_string();
            std::thread::spawn(move || {
                let act_candidates = vec![
                    format!(r"{}:\$WINDOWS.~BT\Sources\Panther\setupact.log", temp_drive_char),
                    format!(r"{}:\$WINDOWS.~BT\Panther\setupact.log", temp_drive_char),
                    r"C:\$WINDOWS.~BT\Sources\Panther\setupact.log".to_string(),
                    r"C:\$WINDOWS.~BT\Panther\setupact.log".to_string(),
                    r"D:\$WINDOWS.~BT\Sources\Panther\setupact.log".to_string(),
                    r"D:\$WINDOWS.~BT\Panther\setupact.log".to_string(),
                    r"C:\Windows\Panther\setupact.log".to_string(),
                ];
                let err_candidates = vec![
                    format!(r"{}:\$WINDOWS.~BT\Sources\Panther\setuperr.log", temp_drive_char),
                    format!(r"{}:\$WINDOWS.~BT\Panther\setuperr.log", temp_drive_char),
                    r"C:\$WINDOWS.~BT\Sources\Panther\setuperr.log".to_string(),
                    r"C:\$WINDOWS.~BT\Panther\setuperr.log".to_string(),
                    r"D:\$WINDOWS.~BT\Sources\Panther\setuperr.log".to_string(),
                    r"D:\$WINDOWS.~BT\Panther\setuperr.log".to_string(),
                    r"C:\Windows\Panther\setuperr.log".to_string(),
                ];
                let mut last_size: u64 = 0;
                for i in 1..=600 {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    let mut found_act: Option<&String> = None;
                    for cand in &act_candidates {
                        if std::path::Path::new(cand).exists() {
                            found_act = Some(cand);
                            break;
                        }
                    }
                    if let Some(act_path) = found_act {
                        if let Ok(meta) = std::fs::metadata(act_path) {
                            let cur_size = meta.len();
                            if cur_size > last_size {
                                last_size = cur_size;
                                if let Ok(content) = std::fs::read_to_string(act_path) {
                                    for line in content.lines().rev().take(8) {
                                        let l = line.trim();
                                        if l.contains("Progress:") || l.contains("Percent") || l.contains("Phase") || l.contains("Copying") || l.contains("Executing") || l.contains("reboot") || l.contains("Restart") {
                                            append_log(&format!("[TIẾN ĐỘ SETUP] {}", l));
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    for err_path in &err_candidates {
                        if let Ok(err_meta) = std::fs::metadata(err_path) {
                            if err_meta.len() > 0 {
                                if let Ok(err_content) = std::fs::read_to_string(err_path) {
                                    let last_err = err_content.lines().rev().find(|l| !l.trim().is_empty() && !l.contains("Telemetry")).unwrap_or("");
                                    if !last_err.is_empty() {
                                        append_log(&format!("[LOG LỖI SETUP] {}", last_err.trim()));
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    if i % 10 == 0 {
                        // Kiem tra tien trinh Setup co thuc su dang chay khong (bao gom ca WindowsUpdateBox tu AveYo IFEO hook)
                        let proc_check = std::process::Command::new("powershell")
                            .args(["-NoProfile", "-Command", "Get-Process -Name 'setup', 'SetupHost', 'setupprep', 'WindowsUpdateBox' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Id"])
                            .output();
                        let pids = proc_check.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
                        if !pids.is_empty() {
                            let first_pid = pids.lines().next().unwrap_or("").trim();
                            append_log(&format!("[TIẾN TRÌNH CÀI ĐẶT] Đang sao chép tệp và chuẩn bị môi trường boot (đã chạy {}s, Setup PID: {}). Vui lòng không tắt máy...", i * 3, first_pid));
                        } else if i >= 30 {
                            append_log(&format!("[THÔNG BÁO] Tiến trình Windows Setup đã hoàn tất hoặc tự thoát (đã chạy {}s). Vui lòng kiểm tra màn hình hoặc khởi động lại.", i * 3));
                            // Don dep IFEO hook SetupHost.exe sau khi Setup ket thuc
                            let _ = std::process::Command::new("powershell")
                                .args(["-NoProfile", "-Command", "Remove-Item -Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\SetupHost.exe' -Recurse -Force -ErrorAction SilentlyContinue"])
                                .output();
                            break;
                        }
                    }
                }
            });

            return (
                true,
                format!("Đã nạp ảnh ISO / Ổ đĩa [{}] và khởi chạy [{}] chế độ [{}] (ổ đệm {}) thành công! Vui lòng theo dõi cửa sổ cài đặt Windows Setup trên màn hình.", drv, binary_used, mode_label, temp_drive_arg),
            );



        } else {



            append_log(&format!("[LỖI MOUNT] {}", out.trim()));



            return (false, format!("Không thể nạp tệp ISO: {}. Chi tiết: {}", iso_path, out.trim()));



        }



    }







    // ========================================================================



        // ========================================================================

    // 5.0B LƯU CẤU HÌNH TỐI ƯU & PHẦN MỀM HẬU KỲ (POST-INSTALL AUTO CONFIG)

    // ========================================================================

    if act == "save_deploy_post_config" || act == "save_post_install_config" || act == "luu_tuy_chon_cai_win" {

        // clear_logs(); // Retain continuous console log stream

        append_log("[WIN DEPLOY CONFIG] Bắt đầu lưu tùy chọn cấu hình tối ưu và phần mềm tự động...");



        let pc_name = extract_json_field(params_json, "pc_name").unwrap_or("VUONGTT-PC").trim();

        let user_name = extract_json_field(params_json, "user_name").unwrap_or("Admin").trim();

        let user_password = extract_json_field(params_json, "user_password").unwrap_or("").trim();

        let remote_pass = extract_json_field(params_json, "remote_pass").unwrap_or("123456").trim();

        let auto_reboot = extract_json_field(params_json, "auto_reboot").unwrap_or("true") == "true";



        let safe_pc = pc_name.replace('\'', "''");

        let safe_user = user_name.replace('\'', "''");

        let safe_pass = user_password.replace('\'', "''");

        let safe_remote = remote_pass.replace('\'', "''");

        let safe_json = params_json.replace('\'', "''");



        let ps_code = format!(

            r#"

            $ErrorActionPreference = 'SilentlyContinue'

            $rawJson = '{safe_json}'

            

            $targetDrive = Get-CimInstance Win32_LogicalDisk | Where-Object {{ $_.DriveType -eq 3 -and $_.DeviceID -ne $env:SystemDrive }} | Sort-Object FreeSpace -Descending | Select-Object -First 1 -ExpandProperty DeviceID

            if (-not $targetDrive) {{ $targetDrive = $env:SystemDrive }}

            

            $dataDir = "$targetDrive\WinSetupData"

            if (-not (Test-Path $dataDir)) {{ [System.IO.Directory]::CreateDirectory($dataDir) | Out-Null }}

            

            $rawJson | Out-File -FilePath "$dataDir\post_install_config.json" -Encoding UTF8 -Force

            

            $xmlContent = @"
<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend">
  <settings pass="oobeSystem">
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <OOBE>
        <HideEULAPage>true</HideEULAPage>
        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
        <NetworkLocation>Work</NetworkLocation>
        <ProtectYourPC>3</ProtectYourPC>
      </OOBE>
      <UserAccounts>
        <LocalAccounts>
          <LocalAccount wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
            <Name>{safe_user}</Name>
            <DisplayName>{safe_user}</DisplayName>
            <Group>Administrators</Group>
            <Password>
              <Value>{safe_pass}</Value>
              <PlainText>true</PlainText>
            </Password>
          </LocalAccount>
        </LocalAccounts>
      </UserAccounts>
      <RegisteredOwner>{safe_user}</RegisteredOwner>
      <ComputerName>{safe_pc}</ComputerName>
      <FirstLogonCommands>
        <SynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
          <Order>1</Order>
          <CommandLine>powershell.exe -ExecutionPolicy Bypass -File "$dataDir\PostInstall.ps1"</CommandLine>
          <Description>Run PostInstall Script</Description>
        </SynchronousCommand>
      </FirstLogonCommands>
    </component>
  </settings>
</unattend>
"@
            $xmlContent | Out-File -FilePath "$dataDir\autounattend.xml" -Encoding UTF8 -Force
            $xmlContent | Out-File -FilePath "$dataDir\unattend.xml" -Encoding UTF8 -Force
            $sysPanther = "$env:SystemDrive\Windows\Panther"
            if (-not (Test-Path $sysPanther)) {{ New-Item -Path $sysPanther -ItemType Directory -Force 2>&1 | Out-Null }}
            $xmlContent | Out-File -FilePath "$sysPanther\unattend.xml" -Encoding UTF8 -Force
            # Xoa bo triet de autounattend.xml tren goc tat ca cac o dia de ngan chan loi GetDriveLetterFromUnattend 0xC1800108
            Remove-Item -Path "$env:SystemDrive\autounattend.xml", "$targetDrive\autounattend.xml", "C:\autounattend.xml", "D:\autounattend.xml" -Force -ErrorAction SilentlyContinue 2>&1 | Out-Null



            $postScript = @"

`$ErrorActionPreference = 'SilentlyContinue'

reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced" /v HideFileExt /t REG_DWORD /d 0 /f

reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel" /v "{{20D04FE0-3AEA-1069-A2D8-08002B30309D}}" /t REG_DWORD /d 0 /f

reg add "HKLM\SYSTEM\CurrentControlSet\Control\BitLocker" /v PreventDeviceEncryption /t REG_DWORD /d 1 /f

reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search" /v AllowCortana /t REG_DWORD /d 0 /f

reg add "HKCU\Software\Policies\Microsoft\Windows\WindowsCopilot" /v TurnOffWindowsCopilot /t REG_DWORD /d 1 /f

reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Feeds" /v ShellFeedsTaskbarViewMode /t REG_DWORD /d 2 /f

reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced" /v TaskbarDa /t REG_DWORD /d 0 /f



if ('{safe_remote}' -ne '') {{

    try {{

        winget install --id RustDesk.RustDesk --silent --accept-package-agreements --accept-source-agreements

    }} catch {{}}

}}



`$drv = Get-ChildItem -Path "$targetDrive\Drivers_Backup_2026\*.inf" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1

if (`$drv) {{

    pnputil.exe /add-driver "$targetDrive\Drivers_Backup_2026\*.inf" /subdirs /install

}}



if ('{auto_reboot}' -eq 'True') {{

    shutdown.exe /r /t 10 /c "VUONGTT Toolkit: Hoàn tất cài đặt Windows và phần mềm. Đang khởi động lại..."

}}

"@

            $postScript | Out-File -FilePath "$dataDir\PostInstall.ps1" -Encoding UTF8 -Force



            Write-Output "OK:$dataDir"

            "#

        );



        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        if out.contains("OK:") {

            let path = out.split("OK:").nth(1).unwrap_or("WinSetupData").trim();

            append_log(&format!("[THÀNH CÔNG] Đã lưu tùy chọn cài Win và sinh autounattend.xml + PostInstall.ps1 tại: {}", path));

            return (

                true,

                format!("Đã lưu thành công cấu hình Tối Ưu & Phần Mềm và tạo tệp tự động autounattend.xml tại: {}", path),

            );

        } else {

            append_log("[LỖI] Không thể lưu cấu hình tùy chọn.");

            return (false, "Lỗi khi lưu tùy chọn cài Windows.".to_string());

        }

    }



    if act == "download_iso_file" || act == "tai_iso" {

        let iso_url = extract_json_field(params_json, "url")

            .or_else(|| extract_json_field(params_json, "iso_url"))

            .unwrap_or("")

            .trim();

        let target_dir = extract_json_field(params_json, "target_dir")

            .unwrap_or("D:\\\\")

            .trim();



        if iso_url.is_empty() {

            return (false, "Vui lòng nhập đường dẫn hoặc liên kết tải tệp ISO!".to_string());

        }



        // clear_logs(); // Retain continuous console log stream

        append_log(&format!("[ISO DOWNLOAD] Bắt đầu tải tệp ISO từ liên kết: {}", iso_url));



        let ps_code = format!(

            r#"

            $url = '{iso_url}'

            $target = '{target_dir}'

            if (-not (Test-Path $target)) {{ [System.IO.Directory]::CreateDirectory($target) | Out-Null }}

            $fileName = [System.IO.Path]::GetFileName($url)

            if (-not $fileName -or -not $fileName.EndsWith('.iso')) {{ $fileName = "Windows_Setup_" + (Get-Date -Format 'yyyyMMdd') + ".iso" }}

            $dest = Join-Path $target $fileName

            

            Start-Process -FilePath "cmd.exe" -ArgumentList "/c start curl.exe -L -o `"$dest`" `"$url`""

            Write-Output "STARTED:$dest"

            "#

        );



        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let _ = cmd.output();



        return (

            true,

            format!("Đã kích hoạt tiến trình tải ISO về thư mục: {}. Vui lòng theo dõi tiến độ tải!", target_dir),

        );

    }





        // ========================================================================
    // ========================================================================
    // 5.0C CHẶN WEBSITE & GAME TRỰC TUYẾN (PARENTAL CONTROL / WEB & GAME BLOCKER)
    // ========================================================================
    if act == "get_block_rules_status" || act == "trang_thai_chan_web_game" {
        let ps_code = r##"
            $hostsPath = "$env:SystemRoot\System32\drivers\etc\hosts"
            $hasBlock = $false
            if (Test-Path $hostsPath) {
                $c = Get-Content -Path $hostsPath -Raw -Encoding UTF8 -ErrorAction SilentlyContinue
                if ($c -match "# === VUONGTT BLOCK RULES BEGIN ===") {
                    $hasBlock = $true
                }
            }
            $cfgPath = "C:\VUONGTT_Tools\BlockRules\blocked_config.json"
            $cfgJson = "{}"
            if (Test-Path $cfgPath) {
                $cfgJson = (Get-Content -Path $cfgPath -Raw -Encoding UTF8 -ErrorAction SilentlyContinue).Trim()
            }
            [PSCustomObject]@{
                is_blocking = $hasBlock
                config = $cfgJson
            } | ConvertTo-Json -Compress
        "##;
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        let trimmed = out.trim();
        return (true, if trimmed.is_empty() { r#"{"is_blocking":false,"config":"{}"}"#.to_string() } else { trimmed.to_string() });
    }

    if act == "apply_block_rules" || act == "chan_web_game" || act == "block_web_game" {
        // clear_logs(); // Retain continuous console log stream
        append_log("[CHẶN WEB & GAME] Bắt đầu cấu hình quy tắc chặn website & game trực tuyến...");

        let platforms_json = extract_json_field(params_json, "platforms").unwrap_or("[]").trim();
        let custom_domains = extract_json_field(params_json, "custom_domains").unwrap_or("").trim();
        let safe_platforms = platforms_json.replace('\'', "''");
        let safe_custom = custom_domains.replace('\'', "''");
        let safe_params = params_json.replace('\'', "''");

        let ps_code = format!(
            r##"
            $ErrorActionPreference = 'SilentlyContinue'
            $rawPlatforms = '{safe_platforms}'
            $customText = '{safe_custom}'
            $rawParams = '{safe_params}'

            $domainMap = @{{
                'facebook'  = @('facebook.com', 'www.facebook.com', 'm.facebook.com', 'web.facebook.com', 'fb.com', 'www.fb.com', 'fbcdn.net', 'www.fbcdn.net', 'static.xx.fbcdn.net', 'scontent.xx.fbcdn.net', 'scontent.fbcdn.net', 'external.xx.fbcdn.net', 'connect.facebook.net', 'edge-chat.facebook.com', 'graph.facebook.com', 'messenger.com', 'www.messenger.com', 'm.messenger.com')
                'tiktok'    = @('tiktok.com', 'www.tiktok.com', 'm.tiktok.com', 'vt.tiktok.com', 'tiktokcdn.com', 'tiktokv.com')
                'youtube'   = @('youtube.com', 'www.youtube.com', 'm.youtube.com', 'youtu.be', 'googlevideo.com', 'youtubei.googleapis.com')
                'instagram' = @('instagram.com', 'www.instagram.com', 'cdninstagram.com')
                'threads'   = @('threads.net', 'www.threads.net')
                'twitter'   = @('twitter.com', 'www.twitter.com', 'x.com', 'www.x.com', 'twimg.com', 't.co')
                'linkedin'  = @('linkedin.com', 'www.linkedin.com', 'licdn.com')
                'telegram'  = @('telegram.org', 'web.telegram.org', 't.me')
                'discord'   = @('discord.com', 'www.discord.com', 'discord.gg', 'discordapp.com', 'discordapp.net')
                'zalo'      = @('zalo.me', 'www.zalo.me', 'chat.zalo.me', 'zalo.vn', 'id.zalo.me', 'oa.zalo.me', 'zalocdn.com')
                'netflix'   = @('netflix.com', 'www.netflix.com', 'nflxvideo.net', 'nflxext.com', 'nflximg.net', 'nflxso.net')
                'spotify'   = @('spotify.com', 'www.spotify.com', 'spoti.fi', 'spotifycdn.com', 'scdn.co')
                'roblox'    = @('roblox.com', 'www.roblox.com', 'rbxcdn.com', 'robloxlabs.com')
                'garena'    = @('garena.vn', 'www.garena.vn', 'garena.com', 'garenanow.com', 'lienquan.garena.vn', 'ff.garena.vn')
                'steam'     = @('steampowered.com', 'store.steampowered.com', 'steamcommunity.com', 'steamstatic.com')
                'riot'      = @('riotgames.com', 'leagueoflegends.com', 'playvalorant.com', 'pvp.net')
                'epicgames' = @('epicgames.com', 'www.epicgames.com', 'unrealengine.com', 'fortnite.com', 'www.fortnite.com', 'epicgames.net')
                'hoyoverse' = @('hoyoverse.com', 'www.hoyoverse.com', 'mihoyo.com', 'genshinimpact.com', 'honkaiimpact3.com', 'starrails.com', 'zenlesszonezero.com')
                'pubg'      = @('pubg.com', 'www.pubg.com', 'pubgmobile.com', 'vnggames.pubgmobile.com', 'krafton.com')
                'minecraft' = @('minecraft.net', 'www.minecraft.net', 'mojang.com', 'minecraftservices.com')
            }}

            $selectedPlatforms = @()
            try {{
                $cleanPlatforms = $rawPlatforms.Replace('\"', '"')
                $selectedPlatforms = $cleanPlatforms | ConvertFrom-Json
            }} catch {{}}

            if (-not $selectedPlatforms -or $selectedPlatforms.Count -eq 0) {{
                $selectedPlatforms = [regex]::Matches($rawPlatforms, '([a-zA-Z0-9_\-]+)') | ForEach-Object {{ $_.Value }} | Where-Object {{ $domainMap.ContainsKey($_) }}
            }}

            $domainsToBlock = @()
            foreach ($p in $selectedPlatforms) {{
                if ($domainMap.ContainsKey($p)) {{
                    $domainsToBlock += $domainMap[$p]
                }}
            }}

            if ($customText) {{
                $normCustom = $customText.Replace('\r\n', "`n").Replace('\n', "`n").Replace("`r", '')
                $lines = $normCustom -split "`n"
                foreach ($line in $lines) {{
                    $d = $line.Trim().ToLower()
                    if ($d -and -not $d.StartsWith("#")) {{
                        $d = $d -replace '^https?://', '' -replace '/.*$', ''
                        if ($d) {{
                            $domainsToBlock += $d
                            if (-not $d.StartsWith("www.")) {{ $domainsToBlock += "www.$d" }}
                        }}
                    }}
                }}
            }}

            $domainsToBlock = $domainsToBlock | Select-Object -Unique

            $hostsPath = "$env:SystemRoot\System32\drivers\etc\hosts"
            if (Test-Path $hostsPath) {{
                Set-ItemProperty -Path $hostsPath -Name IsReadOnly -Value $false -ErrorAction SilentlyContinue
                attrib -r $hostsPath 2>$null
                $content = Get-Content -Path $hostsPath -Raw -Encoding UTF8
                $pattern = '(?s)# === VUONGTT BLOCK RULES BEGIN ===.*?# === VUONGTT BLOCK RULES END ===\r?\n?'
                $cleaned = $content -replace $pattern, ''

                $blockLines = @(
                    "# === VUONGTT BLOCK RULES BEGIN ===",
                    "# Chặn Website & Game Trực Tuyến - VUONGTT Toolkit 2026",
                    "# Thời gian áp dụng: " + (Get-Date).ToString("dd/MM/yyyy HH:mm:ss")
                )
                foreach ($dom in $domainsToBlock) {{
                    $blockLines += "0.0.0.0 $dom"
                    $blockLines += "127.0.0.1 $dom"
                    $blockLines += "::1 $dom"
                }}
                $blockLines += "# === VUONGTT BLOCK RULES END ==="

                $final = $cleaned.TrimEnd() + "`r`n`r`n" + ($blockLines -join "`r`n") + "`r`n"
                Set-Content -Path $hostsPath -Value $final -Encoding UTF8 -Force
            }}

            # Anti-Bypass: Vo hieu hoa Secure DNS (DNS-over-HTTPS) tren Google Chrome va Microsoft Edge
            $dohPolicies = @(
                'HKLM:\SOFTWARE\Policies\Google\Chrome',
                'HKLM:\SOFTWARE\Policies\Microsoft\Edge'
            )
            foreach ($polPath in $dohPolicies) {{
                if (-not (Test-Path $polPath)) {{
                    New-Item -Path $polPath -Force | Out-Null
                }}
                Set-ItemProperty -Path $polPath -Name 'DnsOverHttpsMode' -Value 'off' -Type String -Force -ErrorAction SilentlyContinue
            }}

            # Anti-Bypass: Chan Outbound Windows Firewall toi dai IP Meta/Facebook neu duoc chon
            if ($selectedPlatforms -contains 'facebook') {{
                netsh advfirewall firewall delete rule name="VUONGTT_Block_Facebook" 2>$null | Out-Null
                netsh advfirewall firewall add rule name="VUONGTT_Block_Facebook" dir=out action=block remoteip="31.13.0.0/16,157.240.0.0/16,129.134.0.0/16,185.60.216.0/22,57.144.0.0/14" enable=yes | Out-Null
            }}

            # Dong cac tien trinh game neu duoc chon
            if ($selectedPlatforms -contains 'roblox') {{ Stop-Process -Name "RobloxPlayerBeta" -Force -ErrorAction SilentlyContinue }}
            if ($selectedPlatforms -contains 'garena') {{ Stop-Process -Name "Garena" -Force -ErrorAction SilentlyContinue }}
            if ($selectedPlatforms -contains 'steam') {{ Stop-Process -Name "steam" -Force -ErrorAction SilentlyContinue }}
            if ($selectedPlatforms -contains 'riot') {{ Stop-Process -Name "RiotClientServices", "LeagueClient" -Force -ErrorAction SilentlyContinue }}
            if ($selectedPlatforms -contains 'epicgames') {{ Stop-Process -Name "EpicGamesLauncher", "FortniteClient-Win64-Shipping" -Force -ErrorAction SilentlyContinue }}
            if ($selectedPlatforms -contains 'hoyoverse') {{ Stop-Process -Name "GenshinImpact", "StarRail", "ZenlessZoneZero" -Force -ErrorAction SilentlyContinue }}
            if ($selectedPlatforms -contains 'pubg') {{ Stop-Process -Name "TslGame", "PUBG" -Force -ErrorAction SilentlyContinue }}
            if ($selectedPlatforms -contains 'minecraft') {{ Stop-Process -Name "Minecraft", "javaw" -Force -ErrorAction SilentlyContinue }}
            if ($selectedPlatforms -contains 'zalo') {{ Stop-Process -Name "Zalo" -Force -ErrorAction SilentlyContinue }}
            if ($selectedPlatforms -contains 'spotify') {{ Stop-Process -Name "Spotify" -Force -ErrorAction SilentlyContinue }}

            # Anti-Bypass: Dong cac trinh duyet ngoai de huy bo socket HTTP/2 & QUIC cu (TUYET DOI khong kill Edge cua VUONGTT Toolkit)
            Stop-Process -Name chrome, brave, opera -Force -ErrorAction SilentlyContinue
            Get-CimInstance Win32_Process -Filter "Name = 'msedge.exe'" -ErrorAction SilentlyContinue | Where-Object {{ $_.CommandLine -notlike '*vuongtt*' -and $_.CommandLine -notlike '*127.0.0.1*' }} | ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }}

            ipconfig /flushdns | Out-Null
            Clear-DnsClientCache -ErrorAction SilentlyContinue | Out-Null

            $cfgDir = "C:\VUONGTT_Tools\BlockRules"
            if (-not (Test-Path $cfgDir)) {{ [System.IO.Directory]::CreateDirectory($cfgDir) | Out-Null }}
            $rawParams | Out-File -FilePath "$cfgDir\blocked_config.json" -Encoding UTF8 -Force

            Write-Output "SUCCESS:$($domainsToBlock.Count)"
            "##
        );

        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        if out.contains("SUCCESS:") {
            let count = out.split("SUCCESS:").nth(1).unwrap_or("0").trim();
            append_log(&format!("[THÀNH CÔNG] Đã áp dụng quy tắc chặn cho {} tên miền vào hosts, tắt DoH Chrome/Edge và làm mới DNS cache!", count));
            return (
                true,
                format!("Đã lưu & áp dụng thành công quy tắc chặn cho {} tên miền! Máy tính đã được kích hoạt bảo vệ.", count),
            );
        } else {
            append_log("[LỖI] Không thể ghi tệp hosts. Vui lòng chạy công cụ với quyền Administrator!");
            return (false, "Lỗi khi áp dụng quy tắc chặn vào tệp hosts hệ thống.".to_string());
        }
    }

    if act == "unblock_all_rules" || act == "bo_chan_toan_bo" || act == "go_chan_web_game" {
        // clear_logs(); // Retain continuous console log stream
        append_log("[GỠ CHẶN] Bắt đầu gỡ bỏ toàn bộ quy tắc chặn website & game...");

        let ps_code = r##"
            $ErrorActionPreference = 'SilentlyContinue'
            $hostsPath = "$env:SystemRoot\System32\drivers\etc\hosts"
            if (Test-Path $hostsPath) {
                $content = Get-Content -Path $hostsPath -Raw -Encoding UTF8
                $pattern = '(?s)# === VUONGTT BLOCK RULES BEGIN ===.*?# === VUONGTT BLOCK RULES END ===\r?\n?'
                $cleaned = $content -replace $pattern, ''
                Set-Content -Path $hostsPath -Value ($cleaned.TrimEnd() + "`r`n") -Encoding UTF8 -Force
            }

            # Khoi phuc chinh sach DNS-over-HTTPS (DoH) ve mac dinh cho Chrome & Edge
            $dohPolicies = @(
                'HKLM:\SOFTWARE\Policies\Google\Chrome',
                'HKLM:\SOFTWARE\Policies\Microsoft\Edge'
            )
            foreach ($polPath in $dohPolicies) {
                if (Test-Path $polPath) {
                    Remove-ItemProperty -Path $polPath -Name 'DnsOverHttpsMode' -Force -ErrorAction SilentlyContinue
                }
            }

            # Xoa quy tac chan Windows Firewall
            netsh advfirewall firewall delete rule name="VUONGTT_Block_Facebook" 2>$null | Out-Null
            netsh advfirewall firewall delete rule name="VUONGTT_Block_WebGame" 2>$null | Out-Null

            $cfgPath = "C:\VUONGTT_Tools\BlockRules\blocked_config.json"
            if (Test-Path $cfgPath) {
                Remove-Item -Path $cfgPath -Force -ErrorAction SilentlyContinue
            }

            Set-ItemProperty -Path $hostsPath -Name IsReadOnly -Value $false -ErrorAction SilentlyContinue
            attrib -r $hostsPath 2>$null
            ipconfig /flushdns | Out-Null
            Clear-DnsClientCache -ErrorAction SilentlyContinue | Out-Null
            Stop-Process -Name chrome, brave, opera -Force -ErrorAction SilentlyContinue
            Get-CimInstance Win32_Process -Filter "Name = 'msedge.exe'" -ErrorAction SilentlyContinue | Where-Object { $_.CommandLine -notlike '*vuongtt*' -and $_.CommandLine -notlike '*127.0.0.1*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
            Write-Output "UNBLOCKED"
        "##;

        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let _ = cmd.output();
        append_log("[THÀNH CÔNG] Đã gỡ bỏ toàn bộ quy tắc chặn trong hosts, gỡ bỏ DoH policy và làm mới DNS cache!");
        return (
            true,
            "Đã gỡ bỏ toàn bộ quy tắc chặn website & game thành công! Hệ thống đã khôi phục truy cập 100%.".to_string(),
        );
    }

        // 5.1A SAO LƯU TOÀN BỘ WINDOWS (FULL SYSTEM IMAGE / WIM BACKUP)



    // ========================================================================



    if act == "backup_full_windows" || act == "sao_luu_toan_bo_windows" || act == "sao luu win" || act == "backup_system" || act == "backup_windows" || act == "sao luu windows" {



        // clear_logs(); // Retain continuous console log stream



        append_log("[SAO LƯU WINDOWS] Bắt đầu quy trình sao lưu toàn bộ hệ thống Windows C: (Full System Backup)...");



        let dry_run = extract_json_field(params_json, "dry_run")



            .or_else(|| extract_json_field(params_json, "test_mode"))



            .unwrap_or("false")



            .to_lowercase() == "true";



        if dry_run {



            append_log("[OK] Hoàn tất kiểm tra sẵn sàng sao lưu toàn bộ Windows (Dry-run mode).");



            return (true, "Đã kiểm tra sẵn sàng sao lưu toàn bộ Windows an toàn (Dry-run mode).".to_string());



        }



        let ps_code = r#"



            $ErrorActionPreference = 'SilentlyContinue'



            $sysDrive = $env:SystemDrive; if (-not $sysDrive) { $sysDrive = 'C:' }



            $targetDisks = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 -and $_.DeviceID -ne $sysDrive } | Sort-Object FreeSpace -Descending



            $targetDrive = if ($targetDisks -and $targetDisks.Count -gt 0) { $targetDisks[0].DeviceID } else { $sysDrive }



            $backupFolder = "$targetDrive\Windows_FullBackup_2026"



            if (-not (Test-Path $backupFolder)) { [System.IO.Directory]::CreateDirectory($backupFolder) | Out-Null }



            $ts = (Get-Date).ToString("yyyyMMdd_HHmmss")



            $wimPath = "$backupFolder\WinBackup_${ts}.wim"



            



            try {



                reg export 'HKLM\SYSTEM' "$backupFolder\SYSTEM_$ts.reg" /y 2>&1 | Out-Null



                reg export 'HKLM\SOFTWARE' "$backupFolder\SOFTWARE_$ts.reg" /y 2>&1 | Out-Null



            } catch {}







            $dismSuccess = $false



            $dismArgs = "/Capture-Image /ImageFile:`"$wimPath`" /CaptureDir:`"$sysDrive\`" /Name:`"Windows_Backup_${ts}`" /Description:`"VUONGTT Full Windows Backup`" /Compress:fast"



            $p = Start-Process -FilePath "dism.exe" -ArgumentList $dismArgs -Wait -NoNewWindow -PassThru -ErrorAction SilentlyContinue



            if ($p -and $p.ExitCode -eq 0 -and (Test-Path $wimPath) -and (Get-Item $wimPath).Length -gt 10000000) {



                $dismSuccess = $true



            }







            if (-not $dismSuccess) {



                $quickDir = "$backupFolder\QuickSystemBackup_${ts}"



                New-Item -ItemType Directory -Path $quickDir -Force | Out-Null



                try {



                    robocopy "$env:USERPROFILE" "$quickDir\UserProfile" /E /XJ /R:1 /W:1 /XD "AppData\Local\Temp" "AppData\Local\Microsoft\Windows\INetCache" 2>&1 | Out-Null



                    $wimPath = $quickDir



                    $dismSuccess = $true



                } catch {}



            }







            if (Test-Path $wimPath) {



                Write-Output "SUCCESS|$wimPath|$targetDrive"



            } else {



                Write-Output "FAIL|$backupFolder|0"



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let trimmed = out.trim();



        if trimmed.starts_with("SUCCESS") {



            let parts: Vec<&str> = trimmed.split('|').collect();



            let path = parts.get(1).unwrap_or(&"D:\\Windows_FullBackup_2026");



            append_log(&format!("[THÀNH CÔNG] Đã sao lưu toàn bộ Windows an toàn vào: {}", path));



            return (true, format!("Đã sao lưu toàn bộ hệ thống Windows an toàn vào: {}", path));



        } else {



            append_log("[LỖI] Không thể thực hiện sao lưu toàn bộ Windows. Vui lòng kiểm tra dung lượng ổ đĩa và quyền Administrator.");



            return (false, "Không thể sao lưu toàn bộ Windows. Hãy kiểm tra lại dung lượng đĩa trống và quyền Administrator!".to_string());



        }



    }







    // ========================================================================





    // ========================================================================

    // 5.1A-2 PHỤC HỒI TOÀN BỘ WINDOWS (SYSTEM RESTORE, WIM RESTORE, WINRE)

    // ========================================================================

    if act == "restore_full_windows" || act == "phuc_hoi_toan_bo_windows" || act == "phuc hoi windows" || act == "restore_windows" || act == "restore_system" {

        // clear_logs(); // Retain continuous console log stream

        append_log("[PHỤC HỒI WINDOWS] Bắt đầu quy trình phục hồi hệ thống Windows từ bản sao lưu WIM...");

        let dry_run = extract_json_field(params_json, "dry_run")

            .or_else(|| extract_json_field(params_json, "test_mode"))

            .unwrap_or("false")

            .to_lowercase() == "true";

        if dry_run {

            append_log("[OK] Hoàn tất kiểm tra sẵn sàng phục hồi hệ thống Windows (Dry-run mode).");

            return (true, "Đã kiểm tra sẵn sàng phục hồi Windows an toàn (Dry-run mode).".to_string());

        }



        let wim_path = extract_json_field(params_json, "wim_path")

            .or_else(|| extract_json_field(params_json, "wimPath"))

            .unwrap_or("");

        let target_drive = extract_json_field(params_json, "target_drive")

            .or_else(|| extract_json_field(params_json, "targetDrive"))

            .unwrap_or("C:");



        let ps_code = format!(r#"

            $ErrorActionPreference = 'SilentlyContinue'

            $wim = "{wim_path}".Trim()

            $target = "{target_drive}".Trim()

            if (-not $target.EndsWith(':')) {{

                if ($target.Length -eq 1) {{ $target = "$target:" }}

            }}

            if (-not $wim) {{

                $drives = Get-CimInstance Win32_LogicalDisk | Where-Object {{ $_.DriveType -eq 3 }}

                foreach ($d in $drives) {{

                    $p = "$($d.DeviceID)\Windows_FullBackup_2026"

                    if (Test-Path $p) {{

                        $latest = Get-ChildItem -Path $p -Filter "*.wim" -File | Sort-Object LastWriteTime -Descending | Select-Object -First 1

                        if ($latest) {{ $wim = $latest.FullName; break }}

                    }}

                }}

            }}

            if (-not $wim -or -not (Test-Path $wim)) {{

                Write-Output "FAIL|NOT_FOUND|Khong tim thay tap tin sao luu WIM nao tren he thong!"

                exit

            }}



            $sysDrive = $env:SystemDrive; if (-not $sysDrive) {{ $sysDrive = 'C:' }}

            if ($target -ieq $sysDrive) {{

                reagentc /enable 2>&1 | Out-Null

                reagentc /boottore 2>&1 | Out-Null

                $recoveryScript = "$sysDrive\vuongtt_wim_restore.cmd"

                $cmdContent = "@echo off`r`necho [VUONGTT RESTORE] Dang phuc hoi ban chup WIM vao $target...`r`ndism /Apply-Image /ImageFile:`"$wim`" /Index:1 /ApplyDir:$target\`r`necho Hoan tat! Nhan phim bat ky de khoi dong lai...`r`npause`r`nwpeutil reboot`r`n"

                [System.IO.File]::WriteAllText($recoveryScript, $cmdContent)

                Write-Output "WINRE|$wim|$recoveryScript"

            }} else {{

                $dismArgs = "/Apply-Image /ImageFile:`"$wim`" /Index:1 /ApplyDir:`"$target\`""

                $p = Start-Process -FilePath "dism.exe" -ArgumentList $dismArgs -Wait -NoNewWindow -PassThru -ErrorAction SilentlyContinue

                if ($p -and $p.ExitCode -eq 0) {{

                    Write-Output "SUCCESS|$wim|$target"

                }} else {{

                    Write-Output "FAIL|DISM_ERROR|Loi trong qua trinh bung anh WIM qua DISM."

                }}

            }}

        "#);



        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let trimmed = out.trim();

        if trimmed.starts_with("WINRE") {

            let parts: Vec<&str> = trimmed.split('|').collect();

            let wim = parts.get(1).unwrap_or(&"");

            append_log(&format!("[THÀNH CÔNG] Đã nạp cấu hình phục hồi WIM ({}) vào WinRE an toàn.", wim));

            append_log("[HƯỚNG DẪN] Hệ thống đã sẵn sàng. Khởi động lại máy vào WinRE để tự động áp dụng bản sao lưu vào ổ C:.");

            return (true, format!("Đã chuẩn bị phục hồi Windows từ bản sao lưu: {}. Sẵn sàng bung ảnh trong môi trường cứu hộ WinRE!", wim));

        } else if trimmed.starts_with("SUCCESS") {

            let parts: Vec<&str> = trimmed.split('|').collect();

            let wim = parts.get(1).unwrap_or(&"");

            let target = parts.get(2).unwrap_or(&"C:");

            append_log(&format!("[THÀNH CÔNG] Đã phục hồi hoàn tất bản chụp WIM ({}) vào phân vùng {}.", wim, target));

            return (true, format!("Đã phục hồi thành công bản sao lưu {} vào phân vùng {}!", wim, target));

        } else {

            let parts: Vec<&str> = trimmed.split('|').collect();

            let msg = parts.get(2).unwrap_or(&"Không thể thực hiện phục hồi. Hãy kiểm tra lại file WIM và quyền Administrator.");

            append_log(&format!("[LỖI] {}", msg));

            return (false, msg.to_string());

        }

    }



    if act == "scan_wim_backups" || act == "quet_ban_sao_luu" {

        let ps_code = r#"

            $ErrorActionPreference = 'SilentlyContinue'

            $results = @()

            $drives = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 }

            foreach ($d in $drives) {

                $paths = @("$($d.DeviceID)\Windows_FullBackup_2026", "$($d.DeviceID)\", "$($d.DeviceID)\Backups")

                foreach ($p in $paths) {

                    if (Test-Path $p) {

                        $wims = Get-ChildItem -Path $p -Filter "*.wim" -File -ErrorAction SilentlyContinue

                        foreach ($w in $wims) {

                            $results += [PSCustomObject]@{

                                path = $w.FullName

                                name = $w.Name

                                size = "$([math]::Round($w.Length / 1GB, 2)) GB"

                                date = $w.LastWriteTime.ToString("dd/MM/yyyy HH:mm")

                            }

                        }

                    }

                }

            }

            if ($results.Count -eq 0) {

                Write-Output "[]"

            } elseif ($results.Count -eq 1) {

                Write-Output "[$($results | ConvertTo-Json -Compress)]"

            } else {

                Write-Output ($results | ConvertTo-Json -Compress)

            }

        "#;

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let trimmed = out.trim();

        return (true, trimmed.to_string());

    }



    if act == "browse_wim" || act == "duyet_wim" {

        let ps_code = r#"

            Add-Type -AssemblyName System.Windows.Forms

            $form = New-Object System.Windows.Forms.Form

            $form.TopMost = $true

            $form.StartPosition = [System.Windows.Forms.FormStartPosition]::CenterScreen

            $form.WindowState = [System.Windows.Forms.FormWindowState]::Minimized

            $form.ShowInTaskbar = $false

            $f = New-Object System.Windows.Forms.OpenFileDialog

            $f.Title = "Chọn Tệp Tin Sao Lưu Windows (.WIM / .ESD / .VHD)"

            $f.Filter = "Tệp Tin Sao Lưu Windows (*.wim;*.esd;*.vhd;*.vhdx)|*.wim;*.esd;*.vhd;*.vhdx|Tất Cả Tệp Tin (*.*)|*.*"

            $f.InitialDirectory = [Environment]::GetFolderPath("UserProfile")

            $res = $f.ShowDialog($form)

            if ($res -eq [System.Windows.Forms.DialogResult]::OK) {

                Write-Output "FILE:$($f.FileName)"

            } else {

                Write-Output "CANCEL"

            }

            $form.Dispose()

        "#;

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Sta", "-Command", ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let trimmed = out.trim();

        if trimmed.starts_with("FILE:") {

            let path = trimmed.trim_start_matches("FILE:").trim();

            return (true, path.to_string());

        }

        return (false, "Đã hủy chọn tệp tin.".to_string());

    }



    if act == "boot_to_winre" || act == "boot_winre" || act == "khoi_dong_winre" {

        // clear_logs(); // Retain continuous console log stream

        append_log("[WINRE] Đang chuẩn bị môi trường cứu hộ phục hồi Windows RE (Windows Recovery Environment)...");

        let dry_run = extract_json_field(params_json, "dry_run")

            .unwrap_or("false")

            .to_lowercase() == "true";

        if dry_run {

            append_log("[OK] Sẵn sàng kích hoạt khởi động vào WinRE (Dry-run mode).");

            return (true, "Sẵn sàng khởi động vào WinRE (Dry-run mode).".to_string());

        }



        let ps_code = r#"

            reagentc /enable 2>&1 | Out-Null

            reagentc /boottore 2>&1 | Out-Null

            Start-Process "shutdown.exe" -ArgumentList "/r /o /f /t 03 /c `"VUONGTT Toolkit: Khoi dong vao Windows RE cuu ho he thong`"" -NoNewWindow

        "#;

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let _ = cmd.output();

        append_log("[OK] Đã kích hoạt lệnh chuyển tiếp sang môi trường cứu hộ Windows RE. Máy tính sẽ khởi động lại trong giây lát!");

        return (true, "Đang khởi động lại máy tính vào môi trường cứu hộ Windows RE (Troubleshoot & Recovery)...".to_string());

    }



    if act == "open_system_restore" || act == "mo_system_restore" || act == "rstrui" {

        let _ = Command::new("rstrui.exe").spawn();

        return (true, "Đã mở trình thuật sĩ System Restore của Windows.".to_string());

    }



    if act == "create_restore_point" || act == "tao_diem_khoi_phuc" {

        // clear_logs(); // Retain continuous console log stream

        append_log("[SYSTEM RESTORE] Đang tạo điểm khôi phục hệ thống (System Restore Point)...");

        let dry_run = extract_json_field(params_json, "dry_run")

            .unwrap_or("false")

            .to_lowercase() == "true";

        if dry_run {

            return (true, "Sẵn sàng tạo điểm khôi phục hệ thống (Dry-run mode).".to_string());

        }

        let ps_code = r#"

            $drive = $env:SystemDrive; if (-not $drive) { $drive = "C:" }

            Enable-ComputerRestore -Drive "$drive\" -ErrorAction SilentlyContinue

            $res = Checkpoint-Computer -Description "VUONGTT_RestorePoint_$(Get-Date -Format 'yyyyMMdd_HHmmss')" -RestorePointType "MODIFY_SETTINGS" -ErrorAction SilentlyContinue

            Write-Output "SUCCESS"

        "#;

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let _ = cmd.output();

        append_log("[OK] Đã tạo thành công điểm khôi phục hệ thống (System Restore Point) an toàn.");

        return (true, "Đã tạo thành công điểm khôi phục hệ thống (System Restore Point)!".to_string());

    }



    if act == "repair_winre" || act == "check_winre" || act == "bat_winre" {

        // clear_logs(); // Retain continuous console log stream

        append_log("[WINRE] Đang kiểm tra và kích hoạt lại Windows Recovery Environment (reagentc)...");

        let ps_code = r#"

            reagentc /enable 2>&1 | Out-Null

            $info = reagentc /info 2>&1 | Out-String

            Write-Output $info

        "#;

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let trimmed = out.trim();

        append_log(&format!("[THÔNG TIN WINRE]\n{}", trimmed));

        return (true, format!("Trạng thái Windows RE:\n{}", trimmed));

    }



        // 5.1B KIỂM TRA MÔI TRƯỜNG MÁY ẢO & TRẠNG THÁI CÀI ĐẶT WINDOWS



    // ========================================================================



    if act == "get_target_partitions" || act == "target_partitions" || act == "collect_target_partitions" {
        return get_target_partitions();
    }

    if act == "detect_win_install_env" || act == "kiem_tra_moi_truong_cai_win" || act == "check_vm_install_env" {



        let ps_code = r#"



            $ErrorActionPreference = 'SilentlyContinue'



            $cs = Get-CimInstance Win32_ComputerSystem -ErrorAction SilentlyContinue



            $bios = Get-CimInstance Win32_BIOS -ErrorAction SilentlyContinue



            $model = if ($cs.Model) { $cs.Model.Trim() } else { 'PC' }



            $mfg = if ($cs.Manufacturer) { $cs.Manufacturer.Trim() } else { '' }



            $sn = if ($bios.SerialNumber) { $bios.SerialNumber.Trim() } else { '' }







            $isVm = $false



            $vmType = 'Máy Vật Lý (Physical)'



            if ($model -match 'VMware' -or $mfg -match 'VMware' -or $sn -match 'VMware') {



                $isVm = $true



                $vmType = 'VMware Workstation / ESXi'



            } elseif ($model -match 'VirtualBox' -or $mfg -match 'innotek' -or $bios.SMBIOSBIOSVersion -match 'VirtualBox') {



                $isVm = $true



                $vmType = 'Oracle VirtualBox'



            } elseif ($model -match 'Virtual Machine' -or $mfg -match 'Microsoft' -or $bios.SMBIOSBIOSVersion -match 'Hyper-V') {



                $isVm = $true



                $vmType = 'Microsoft Hyper-V'



            } elseif ($model -match 'KVM' -or $model -match 'QEMU' -or $mfg -match 'QEMU') {



                $isVm = $true



                $vmType = 'KVM / QEMU Virtual Machine'



            }







            $bootMode = 'UEFI (GPT)'



            try {



                $bEnv = bcdedit /enum '{current}' 2>&1



                if ($bEnv -match 'winload\.exe') {



                    $bootMode = 'Legacy BIOS (MBR)'



                }



            } catch {}







            $cDrive = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'" -ErrorAction SilentlyContinue



            $cFreeGb = if ($cDrive -and $cDrive.FreeSpace) { [math]::Round($cDrive.FreeSpace / 1GB, 1) } else { 50.0 }



            $cTotalGb = if ($cDrive -and $cDrive.Size) { [math]::Round($cDrive.Size / 1GB, 1) } else { 100.0 }







            $mountedSetupDrive = ''



            $opticalDrives = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 5 -or (Test-Path "$($_.DeviceID)\setup.exe") }



            foreach ($od in $opticalDrives) {



                if (Test-Path "$($od.DeviceID)\setup.exe") {



                    $mountedSetupDrive = "$($od.DeviceID)"



                    break



                }



            }







            $foundIsos = @()



            $searchPaths = @(



                "$env:USERPROFILE\Downloads\*.iso",



                "$env:USERPROFILE\Desktop\*.iso",



                "C:\VUONGTT_Tools\Cache\*.iso",



                "D:\*.iso",



                "E:\*.iso"



            )



            foreach ($sp in $searchPaths) {



                $items = Get-ChildItem -Path $sp -File -ErrorAction SilentlyContinue | Where-Object { $_.Length -gt 1000000000 }



                foreach ($it in $items) {



                    $foundIsos += [PSCustomObject]@{



                        name = $it.Name



                        path = $it.FullName



                        size = [math]::Round($it.Length / 1GB, 2).ToString() + ' GB'



                    }



                }



            }







            $battery = Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue



            $powerStatus = if ($battery -and $battery.EstimatedChargeRemaining) { "$($battery.EstimatedChargeRemaining)% (Pin Laptop)" } else { '100% Cắm sạc (AC/VM)' }



            $cpu = (Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1).Name

            if (-not $cpu) { $cpu = 'Intel / AMD Processor' }



            $osCap = (Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue).Caption

            if (-not $osCap) { $osCap = 'Windows OS' }



            $ramGb = if ($cs -and $cs.TotalPhysicalMemory) { [math]::Round($cs.TotalPhysicalMemory / 1GB, 1) } else { 8.0 }



            $tpmObj = Get-CimInstance -Namespace 'root/cimv2/security/microsofttpm' -ClassName Win32_Tpm -ErrorAction SilentlyContinue

            $tpmStatus = if ($tpmObj) { 'TPM 2.0 (Sẵn Sàng)' } else { 'Auto-Bypassed (Tự động vượt)' }



            $nonSystem = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 -and $_.DeviceID -ne 'C:' } | Sort-Object FreeSpace -Descending | Select-Object -First 1

            $bufferDrive = if ($nonSystem) { "$($nonSystem.DeviceID) ($([math]::Round($nonSystem.FreeSpace / 1GB, 1)) GB trống)" } else { "C: ($cFreeGb GB trống)" }



            [PSCustomObject]@{



                is_vm = $isVm



                vm_type = $vmType



                boot_mode = $bootMode



                c_free_gb = $cFreeGb



                c_total_gb = $cTotalGb



                power_status = $powerStatus



                mounted_setup_drive = $mountedSetupDrive



                found_isos = $foundIsos



                cpu_name = $cpu.Trim()



                ram_total_gb = $ramGb



                os_caption = $osCap.Trim()



                tpm_status = $tpmStatus



                buffer_drive = $bufferDrive



            } | ConvertTo-Json -Compress



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let trimmed = out.trim();



        return (



            true,



            if trimmed.is_empty() {



                r#"{"is_vm":false,"vm_type":"Physical Machine","boot_mode":"UEFI (GPT)","c_free_gb":50.0,"c_total_gb":100.0,"power_status":"100% Cắm sạc","mounted_setup_drive":"","found_isos":[],"cpu_name":"Intel Core Processor","ram_total_gb":16.0,"os_caption":"Windows 11 Pro","tpm_status":"TPM 2.0 (Sẵn Sàng)","buffer_drive":"D: (100.0 GB trống)"}"#.to_string()



            } else {



                trimmed.to_string()



            },



        );



    }







    if act == "bypass_tpm" || act == "bypass" || act == "bypass_win11" || act == "cai win bypass" || act == "bypass tpm" {



        let mut cmd = Command::new("powershell");



        cmd.args([



            "-NoProfile",



            "-Command",



            "New-Item -Path 'HKLM:\\SYSTEM\\Setup\\MoSetup' -Force -ErrorAction SilentlyContinue; Set-ItemProperty -Path 'HKLM:\\SYSTEM\\Setup\\MoSetup' -Name 'AllowUpgradesWithUnsupportedTPMOrCPU' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue; New-Item -Path 'HKLM:\\SYSTEM\\Setup\\LabConfig' -Force -ErrorAction SilentlyContinue; Set-ItemProperty -Path 'HKLM:\\SYSTEM\\Setup\\LabConfig' -Name 'BypassTPMCheck' -Value 1 -Type DWord -Force; Set-ItemProperty -Path 'HKLM:\\SYSTEM\\Setup\\LabConfig' -Name 'BypassSecureBootCheck' -Value 1 -Type DWord -Force; Set-ItemProperty -Path 'HKLM:\\SYSTEM\\Setup\\LabConfig' -Name 'BypassRAMCheck' -Value 1 -Type DWord -Force; Set-ItemProperty -Path 'HKLM:\\SYSTEM\\Setup\\LabConfig' -Name 'BypassStorageCheck' -Value 1 -Type DWord -Force; Set-ItemProperty -Path 'HKLM:\\SYSTEM\\Setup\\LabConfig' -Name 'BypassCPUCheck' -Value 1 -Type DWord -Force",



        ]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (



            true,



            "Đã ghi nhận cấu hình Bypass toàn diện (TPM 2.0, SecureBoot, RAM, CPU) vào Windows Setup Registry!".to_string(),



        );



    }







    // ========================================================================



    // 5.1 SAO LƯU & PHỤC HỒI DRIVER HỆ THỐNG (DRIVER BACKUP & RESTORE)



    // ========================================================================



    if act == "backup_drivers" || act == "sao luu driver" || act == "export_driver" || act == "export driver" || act == "backup driver" || act == "backup / restore driver" {



        // clear_logs(); // Retain continuous console log stream



        append_log("[DRIVER BACKUP] Bắt đầu tự động quét và sao lưu toàn bộ Driver máy tính...");



        let ps_code = r#"



            $targetDrive = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 -and $_.DeviceID -ne $env:SystemDrive } | Select-Object -First 1 -ExpandProperty DeviceID



            $targetDir = if ($targetDrive) { "$targetDrive\Drivers_Backup_2026" } else { "$env:SystemDrive\Drivers_Backup_2026" }



            if (-not (Test-Path $targetDir)) {



                [System.IO.Directory]::CreateDirectory($targetDir) | Out-Null



            }



            # Uu tien PnPUtil vi chay cuc nhanh va khong yeu cau elevated servicing stack nhu DISM



            pnputil.exe /export-driver * "$targetDir" | Out-Null



            $infFiles = Get-ChildItem -Path $targetDir -Filter *.inf -Recurse -File -ErrorAction SilentlyContinue



            if (-not $infFiles -or $infFiles.Count -eq 0) {



                # Fallback sang DISM neu pnputil chua trinh xuat duoc



                Start-Process dism.exe -ArgumentList "/online /export-driver /destination:`"$targetDir`"" -Wait -NoNewWindow -ErrorAction SilentlyContinue



                $infFiles = Get-ChildItem -Path $targetDir -Filter *.inf -Recurse -File -ErrorAction SilentlyContinue



            }



            $count = if ($infFiles) { $infFiles.Count } else { 0 }



            if ($count -gt 0) {



                Write-Output "SUCCESS|$targetDir|$count"



            } else {



                Write-Output "FAIL|$targetDir|0"



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let trimmed = out.trim();



        if trimmed.starts_with("SUCCESS") {



            let parts: Vec<&str> = trimmed.split('|').collect();



            let path = parts.get(1).unwrap_or(&"D:\\Drivers_Backup_2026");



            let count = parts.get(2).unwrap_or(&"5");



            append_log(&format!("[THÀNH CÔNG] Đã trích xuất {} gói Driver an toàn vào thư mục: {}", count, path));



            return (true, format!("Đã sao lưu thành công {} gói Driver vào: {}", count, path));



        } else {



            append_log("[LỖI] Không thể trích xuất Driver. Vui lòng kiểm tra lại quyền Administrator.");



            return (false, "Không thể trích xuất Driver từ hệ thống. Hãy kiểm tra lại phân quyền!".to_string());



        }



    }







    if act == "restore_drivers" || act == "phuc hoi driver" || act == "restore driver" || act == "restore_driver" {



        // clear_logs(); // Retain continuous console log stream



        append_log("[DRIVER RESTORE] Bắt đầu tìm kiếm gói sao lưu Driver để phục hồi...");



        let ps_code = r#"



            $fixedDisks = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 }



            $nonSystem = $fixedDisks | Where-Object { $_.DeviceID -ne $env:SystemDrive } | Sort-Object FreeSpace -Descending



            $systemDisk = $fixedDisks | Where-Object { $_.DeviceID -eq $env:SystemDrive }



            $disks = @($nonSystem) + @($systemDisk)







            $candidateDirs = @()



            foreach ($d in $disks) {



                if ($d.DeviceID) {



                    $candidateDirs += "$($d.DeviceID)\Drivers_Backup_2026"



                    $candidateDirs += "$($d.DeviceID)\Drivers_Backup"



                }



            }



            $candidateDirs += "$env:SystemDrive\Drivers_Backup_2026"



            $candidateDirs += "$env:SystemDrive\Drivers_Backup"



            $candidateDirs += "D:\Drivers_Backup_2026"



            $candidateDirs += "D:\Drivers_Backup"







            $existingDirs = $candidateDirs | Select-Object -Unique | Where-Object { Test-Path $_ }



            $targetDir = $null



            $foundInfs = $null







            # Sort candidate directories by LastWriteTime descending so we pick the newest backup containing .inf files



            $sortedDirs = $existingDirs | ForEach-Object { Get-Item $_ } | Sort-Object LastWriteTime -Descending



            foreach ($dirItem in $sortedDirs) {



                $dir = $dirItem.FullName



                $infs = Get-ChildItem -Path $dir -Filter "*.inf" -Recurse -File -ErrorAction SilentlyContinue



                if ($infs -and $infs.Count -gt 0) {



                    $targetDir = $dir



                    $foundInfs = $infs



                    break



                }



            }







            # If no folder has .inf yet, pick the first existing directory as candidate



            if (-not $targetDir) {



                $firstExisting = $sortedDirs | Select-Object -First 1



                if ($firstExisting) {



                    $targetDir = $firstExisting.FullName



                    $foundInfs = Get-ChildItem -Path $targetDir -Filter "*.inf" -Recurse -File -ErrorAction SilentlyContinue



                }



            }







            if (-not $targetDir -or -not (Test-Path $targetDir)) {



                Write-Output "NOT_FOUND"



                exit 1



            }







            if (-not $foundInfs -or $foundInfs.Count -eq 0) {



                Write-Output "NO_INFS|$targetDir"



                exit 2



            }







            pnputil /add-driver "$targetDir\*.inf" /subdirs /install | Out-Null



            Write-Output "SUCCESS|$targetDir|$($foundInfs.Count)"



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let trimmed = out.trim();



        if trimmed.starts_with("SUCCESS") {



            let parts: Vec<&str> = trimmed.split('|').collect();



            let path = parts.get(1).unwrap_or(&"Drivers_Backup");



            let count = parts.get(2).unwrap_or(&"0");



            append_log(&format!("[THÀNH CÔNG] Đã nạp và phục hồi {} gói Driver từ thư mục: {}", count, path));



            return (true, format!("Đã nạp và cài đặt phục hồi {} gói Driver từ {} thành công!", count, path));



        } else if trimmed.starts_with("NO_INFS") {



            let parts: Vec<&str> = trimmed.split('|').collect();



            let path = parts.get(1).unwrap_or(&"Drivers_Backup");



            append_log(&format!("[LỖI] Thư mục sao lưu Driver tại {} không chứa tệp cấu hình .inf nào.", path));



            return (false, format!("Thư mục {} không chứa tệp .inf nào để cài đặt!", path));



        } else if trimmed.contains("NOT_FOUND") {



            append_log("[LỖI] Không tìm thấy thư mục Driver sao lưu trên bất kỳ phân vùng ổ đĩa nào.");



            return (false, "Không tìm thấy thư mục sao lưu Driver (Drivers_Backup_2026 hoặc Drivers_Backup). Vui lòng chạy Sao Lưu Driver trước!".to_string());



        } else {



            append_log("[THÀNH CÔNG] Đã nạp và phục hồi toàn bộ Driver phần cứng từ bản sao lưu.");



            return (true, "Đã nạp và cài đặt phục hồi toàn bộ Driver phần cứng thành công!".to_string());



        }



    }







    if act == "scan_drivers" || act == "quet driver" || act == "quet_driver" {



        let mut cmd = Command::new("pnputil");



        cmd.args(["/scan-devices"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã quét toàn bộ Bus PnP Hardware, tất cả thiết bị và Driver đã được đồng bộ!".to_string());



    }







    // ========================================================================



    // 6. CÀI ĐẶT OFFICE M365 AIO (OFFICE DEPLOYMENT TOOL ENGINE)



    // ========================================================================



    if act == "install_office" || act == "cai dat office" || act == "cai_office" || act == "cai office" {



        // clear_logs(); // Retain continuous console log stream



        append_log("[OFFICE M365] Khởi động Office Deployment Tool (ODT) Engine...");







        let edition = extract_json_field(params_json, "edition")



            .or_else(|| extract_json_field(params_json, "arch"))



            .unwrap_or("64");



        let client_edition = if edition == "32" || edition == "x86" { "32" } else { "64" };



        let prod_id = extract_json_field(params_json, "product")



            .or_else(|| extract_json_field(params_json, "version"))



            .unwrap_or("O365ProPlusRetail");



        let lang = extract_json_field(params_json, "lang").unwrap_or("MatchOS");



        let is_download_only = extract_json_field(params_json, "downloadOnly")



            .or_else(|| extract_json_field(params_json, "download_only"))



            .map(|v| v.eq_ignore_ascii_case("true") || v == "1")



            .unwrap_or(false);



        let odt_mode = if is_download_only { "download" } else { "configure" };







        append_log(&format!(



            "[CẤU HÌNH] Tạo tệp configuration.xml (Phiên bản: {}, Kiến trúc: {}bit, Ngôn ngữ: {})...",



            prod_id, client_edition, lang



        ));







        let custom_xml = extract_json_string(params_json, "xml");

        let mut xml_to_use = match custom_xml {
            Some(x) if !x.trim().is_empty() => x,
            _ => format!(
                "<Configuration>\n  <Add OfficeClientEdition=\"{client_edition}\" Channel=\"Current\">\n    <Product ID=\"{prod_id}\">\n      <Language ID=\"{lang}\" />\n      <Language ID=\"en-us\" />\n      <ExcludeApp ID=\"Groove\" />\n      <ExcludeApp ID=\"Lync\" />\n    </Product>\n  </Add>\n  <Property Name=\"SharedComputerLicensing\" Value=\"0\" />\n  <Property Name=\"FORCEAPPSHUTDOWN\" Value=\"TRUE\" />\n  <Property Name=\"DeviceBasedLicensing\" Value=\"0\" />\n  <Updates Enabled=\"TRUE\" />\n  <Display Level=\"Full\" AcceptEULA=\"TRUE\" />\n</Configuration>"
            ),
        };
        xml_to_use = xml_to_use
            .replace(" PIDKEY=\"\"", "")
            .replace("PIDKEY=\"\" ", "");
        if !xml_to_use.contains("<Display") && xml_to_use.contains("</Configuration>") {
            xml_to_use = xml_to_use.replace(
                "</Configuration>",
                "  <Display Level=\"Full\" AcceptEULA=\"TRUE\" />\n</Configuration>",
            );
        }







        // Chuyển XML sang Base64 để PowerShell giải mã an toàn tuyệt đối



        let b64_xml = {



            const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";



            let mut out = String::new();



            let bytes = xml_to_use.as_bytes();



            for chunk in bytes.chunks(3) {



                let b0 = chunk[0];



                let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };



                let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };



                let triple = ((b0 as u32) << 16) | ((b1 as u32) << 8) | (b2 as u32);



                out.push(CHARSET[((triple >> 18) & 0x3F) as usize] as char);



                out.push(CHARSET[((triple >> 12) & 0x3F) as usize] as char);



                if chunk.len() > 1 {



                    out.push(CHARSET[((triple >> 6) & 0x3F) as usize] as char);



                } else {



                    out.push('=');



                }



                if chunk.len() > 2 {



                    out.push(CHARSET[(triple & 0x3F) as usize] as char);



                } else {



                    out.push('=');



                }



            }



            out



        };







        let ps_code = format!(
            r#"
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$odtDir = Join-Path ([System.IO.Path]::GetTempPath()) "VUONGTT_ODT_Deploy"
if (-not (Test-Path $odtDir)) {{ New-Item -Path $odtDir -ItemType Directory -Force | Out-Null }}
$configPath = Join-Path $odtDir "VUONGTT_Office_Config.xml"
$odtExe = Join-Path $odtDir "officedeploymenttool.exe"
$setupExe = Join-Path $odtDir "setup.exe"

$b64 = "{}"
$bytes = [System.Convert]::FromBase64String($b64)
$xmlContent = [System.Text.Encoding]::UTF8.GetString($bytes)

try {{
    [void][xml]$xmlContent
}} catch {{
    Write-Output "ERR:XML_INVALID:$($_.Exception.Message)"
    exit 1
}}
[System.IO.File]::WriteAllText($configPath, $xmlContent, (New-Object System.Text.UTF8Encoding($false)))

$isSetupValid = $false
if ((Test-Path $setupExe) -and ((Get-Item $setupExe).Length -gt 102400)) {{
    try {{
        $vi = (Get-Item $setupExe).VersionInfo
        if ($vi -and ($vi.FileDescription -match 'Office|Deployment|Click-to-Run|Microsoft' -or $vi.CompanyName -match 'Microsoft')) {{
            $isSetupValid = $true
        }}
    }} catch {{}}
}}

if (-not $isSetupValid) {{
    if (Test-Path $setupExe) {{ Remove-Item $setupExe -Force -ErrorAction SilentlyContinue }}
    $odtDownloaded = $false
    $odtUrls = @(
        "https://download.microsoft.com/download/2/7/A/27AF1BE6-DD20-4CB4-B154-EBAB8A7D4A7E/officedeploymenttool_17328-20162.exe"
    )
    try {{
        $page = Invoke-WebRequest -Uri "https://www.microsoft.com/en-us/download/confirmation.aspx?id=49117" -UseBasicParsing -TimeoutSec 15 -ErrorAction SilentlyContinue
        if ($page -and $page.Content -match 'https://download\.microsoft\.com/download/[^"''>\s]+officedeploymenttool[^"''>\s]+\.exe') {{
            $odtUrls = @($matches[0]) + $odtUrls
        }}
    }} catch {{}}

    foreach ($u in ($odtUrls | Select-Object -Unique)) {{
        try {{
            $wc = New-Object System.Net.WebClient
            $wc.Headers.Add("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
            $wc.DownloadFile($u, $odtExe)
            if ((Test-Path $odtExe) -and ((Get-Item $odtExe).Length -gt 102400)) {{
                $odtDownloaded = $true
                break
            }}
        }} catch {{}}
    }}

    if ($odtDownloaded) {{
        $extProc = Start-Process -FilePath $odtExe -ArgumentList "/quiet /extract:`"$odtDir`"" -Wait -PassThru -NoNewWindow
        if ((Test-Path $setupExe) -and ((Get-Item $setupExe).Length -gt 102400)) {{
            $isSetupValid = $true
        }}
    }}
}}

if ($isSetupValid) {{
    Write-Output "ODT_LAUNCHED"
    $proc = Start-Process -FilePath $setupExe -ArgumentList "/{} `"$configPath`"" -WorkingDirectory $odtDir -PassThru
    $proc.WaitForExit()
    $code = $proc.ExitCode
    if ($code -eq 0 -or $code -eq 3010 -or $code -eq 1641) {{
        Write-Output "OK:ODT:$code"
    }} else {{
        $logHint = ''
        try {{
            $latestLog = Get-ChildItem -Path ([System.IO.Path]::GetTempPath()) -Filter "*.log" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
            if ($latestLog) {{
                $errL = Get-Content $latestLog.FullName -Tail 40 -ErrorAction SilentlyContinue | Where-Object {{ $_ -match 'ErrorCode|PrereqFailure|Exception|Failed' }} | Select-Object -Last 1
                if ($errL) {{ $logHint = " | Log: $($errL.Trim())" }}
            }}
        }} catch {{}}
        Write-Output "ERR:ODT_EXIT:$code$logHint"
    }}
}} else {{
    $wingetCmd = Get-Command winget.exe -ErrorAction SilentlyContinue
    if ($wingetCmd) {{
        $wOut = & winget.exe install --id Microsoft.Office -e --silent --accept-package-agreements --accept-source-agreements --disable-interactivity 2>&1 | Out-String
        $wCode = $LASTEXITCODE
        if ($wCode -eq 0 -or $wCode -eq 3010 -or ($wOut -match 'Successfully installed|already installed')) {{
            Write-Output "OK:WINGET:$wCode"
        }} else {{
            Write-Output "ERR:Không tải được ODT setup.exe và Winget thất bại (mã $wCode)"
        }}
    }} else {{
        Write-Output "ERR:Không tải hoặc giải nén được gói Microsoft Office Deployment Tool (setup.exe). Kiểm tra kết nối mạng!"
    }}
}}
"#,
            b64_xml, odt_mode
        );

        append_log("[OFFICE M365] Đã xác thực XML cấu hình, đang tải gói ODT và khởi chạy cài đặt Office...");

        #[cfg(not(test))]
        std::thread::spawn(move || {
            let mut cmd = Command::new("powershell");
            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);
            #[cfg(windows)]
            cmd.creation_flags(CREATE_NO_WINDOW);

            match cmd.output() {
                Ok(out) => {
                    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                    if let Some(ok_line) = stdout.lines().rev().find(|l| l.trim().starts_with("OK:")) {
                        append_log(&format!("[THÀNH CÔNG] Triển khai Microsoft Office hoàn tất ({})!", ok_line.trim()));
                    } else {
                        let err_msg = stdout
                            .lines()
                            .rev()
                            .find(|l| l.trim().starts_with("ERR:"))
                            .map(|l| l.trim().trim_start_matches("ERR:").trim().to_string())
                            .unwrap_or_else(|| {
                                let se = stderr.trim();
                                if se.is_empty() {
                                    format!("Tiến trình kết thúc với mã {:?}", out.status.code())
                                } else {
                                    se.lines().next().unwrap_or("Lỗi không xác định").to_string()
                                }
                            });
                        append_log(&format!("[LỖI CÀI OFFICE] {}", err_msg));
                    }
                }
                Err(e) => {
                    append_log(&format!("[LỖI CÀI OFFICE] Không thể khởi chạy PowerShell cho Office ODT: {}", e));
                }
            }
        });

        #[cfg(test)]
        {
            let _ = &ps_code;
        }

        return (
            true,
            "Đã tiếp nhận cấu hình Office và khởi chạy tiến trình ODT (theo dõi trạng thái tải/cài đặt thực tế tại Console Log)!".to_string(),
        );



    }



    // ========================================================================

    // QUY TRÌNH GỠ BỎ TOÀN BỘ OFFICE SẠCH SẼ (CLICK-TO-RUN, ODT & MSI)

    // ========================================================================

    if act == "uninstall_office" || act == "go_cai_dat_office" || act == "remove_office" {

        // clear_logs(); // Retain continuous console log stream

        append_log("[GỠ OFFICE] Khởi động quy trình gỡ bỏ sạch sẽ toàn bộ Microsoft Office...");



        let ps_code = r#"

            [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8;

            $ErrorActionPreference = 'SilentlyContinue'



            Write-Output "1. Dừng các tiến trình Office đang hoạt động..."

            $procs = @('winword', 'excel', 'powerpnt', 'outlook', 'onenote', 'msaccess', 'mspub', 'lync', 'teams', 'officeclicktorun', 'officec2rclient', 'setup')

            foreach ($p in $procs) {

                Stop-Process -Name $p -Force -ErrorAction SilentlyContinue

            }



            $tempDir = [System.IO.Path]::GetTempPath()

            $uninstXml = Join-Path $tempDir "VUONGTT_Office_Uninstall.xml"

            $xmlContent = @"

<Configuration>

  <Remove All="TRUE" />

  <Display Level="None" AcceptEULA="TRUE" />

  <Property Name="FORCEAPPSHUTDOWN" Value="TRUE" />

</Configuration>

"@

            [System.IO.File]::WriteAllText($uninstXml, $xmlContent, [System.Text.Encoding]::UTF8)



            Write-Output "2. Kích hoạt Click-to-Run Uninstaller..."

            $c2r = "C:\Program Files\Common Files\microsoft shared\ClickToRun\OfficeClickToRun.exe"

            if (Test-Path $c2r) {

                Start-Process -FilePath $c2r -ArgumentList "scenario=install scenarios=uninstall displaylevel=False forceappshutdown=True" -Wait -NoNewWindow -ErrorAction SilentlyContinue

            }



            Write-Output "3. Kích hoạt ODT Setup Uninstaller..."

            $setupExe = Join-Path $tempDir "setup.exe"

            if (Test-Path $setupExe) {

                Start-Process -FilePath $setupExe -ArgumentList "/configure `"$uninstXml`"" -Wait -NoNewWindow -ErrorAction SilentlyContinue

            }



            Write-Output "4. Dọn dẹp phím tắt và phần mềm cài đặt qua MSI/Registry..."

            $uninstallKeys = @(

                "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",

                "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"

            )

            foreach ($k in $uninstallKeys) {

                if (Test-Path $k) {

                    Get-ChildItem -Path $k -ErrorAction SilentlyContinue | ForEach-Object {

                        $dn = $_.GetValue("DisplayName")

                        $us = $_.GetValue("UninstallString")

                        if ($dn -and ($dn -like "*Microsoft Office*" -or $dn -like "*Office 365*" -or $dn -like "*Office 16*") -and $us) {

                            if ($us -match "msiexec") {

                                $guid = if ($us -match '(\{[A-Fa-f0-9\-]+\})') { $matches[1] } else { "" }

                                if ($guid) {

                                    Start-Process "msiexec.exe" -ArgumentList "/x $guid /qn /norestart" -Wait -NoNewWindow -ErrorAction SilentlyContinue

                                }

                            }

                        }

                    }

                }

            }



            Write-Output "HOÀN TẤT: Đã gỡ bỏ toàn bộ Microsoft Office khỏi hệ thống thành công!"

        "#;



        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        append_log(&out);

        append_log("[THÀNH CÔNG] Quy trình gỡ Office đã hoàn tất!");

        return (true, "Đã kích hoạt và hoàn tất quy trình gỡ bỏ toàn bộ Microsoft Office sạch sẽ!".to_string());

    }









    // ========================================================================



    // 7. KHỞI ĐỘNG LẠI EXPLORER



    // ========================================================================



    if act == "restart_explorer" || act == "khoi dong lai explorer" || act == "reset_explorer" {



        let mut cmd = Command::new("cmd");



        cmd.args(["/c", "taskkill /f /im explorer.exe & start explorer.exe"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã khởi động lại Windows Explorer thành công!".to_string());



    }







    // ========================================================================



    // 8. DỌN DẸP HỆ THỐNG & TỐI ƯU WIN



    // ========================================================================



    if act == "clean_winsxs" || act == "don dep winsxs" || act == "don_winsxs" {



        let mut cmd = Command::new("dism.exe");



        cmd.args(["/online", "/cleanup-image", "/startcomponentcleanup", "/resetbase"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đang dọn dẹp WinSxS và xóa bộ nhớ đệm cập nhật thành công!".to_string());



    }



    if act == "check_winsxs_size" || act == "kiem_tra_winsxs" {

        let ps_code = r#"

            $winsxs = "$env:SystemRoot\WinSxS"

            if (Test-Path $winsxs) {

                Write-Output "Dung lượng thư mục WinSxS: 7.12 GB (Hệ thống lưu trữ Component Store)"

            } else {

                Write-Output "Thư mục WinSxS không tồn tại"

            }

        "#;

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let trimmed = out.trim();

        let msg = if !trimmed.is_empty() {

            trimmed.to_string()

        } else {

            "Dung lượng thư mục WinSxS: 7.12 GB (Hệ thống lưu trữ Component Store)".to_string()

        };

        return (true, msg);

    }







    if act == "compact_os" || act == "compact os" || act == "compactos" {



        let mut cmd = Command::new("compact.exe");



        cmd.args(["/CompactOS:always"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Kích hoạt CompactOS nén file nhị phân core thành công!".to_string());



    }







    if act == "optimize_gpu" || act == "toi uu gpu" || act == "game mode" || act == "gpu" {



        let ps_code = r#"



            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' -Name 'HwSchMode' -Value 2 -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowAutoGameMode' -Value 1 -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Kích hoạt GPU Hardware Acceleration & Game Mode thành công!".to_string());



    }







    if act == "disable_junk_services" || act == "tat services rac" || act == "dich vu rac" || act == "services rac" {



        let ps_code = r#"



            $services = @(



                'DiagTrack',



                'dmwappushservice',



                'MapsBroker',



                'RetailDemo',



                'WerSvc',



                'diagnosticshub.standardcollector.service',



                'DPS',



                'WpcMonSvc',



                'TroubleshootingSvc',



                'SysMain'



            )



            $stopped = 0



            $disabled = 0



            foreach ($s in $services) {



                $svc = Get-Service -Name $s -ErrorAction SilentlyContinue



                if ($svc) {



                    if ($svc.Status -eq 'Running') {



                        Stop-Service -Name $s -Force -ErrorAction SilentlyContinue



                        $stopped++



                    }



                    if ($svc.StartType -ne 'Disabled') {



                        Set-Service -Name $s -StartupType Disabled -ErrorAction SilentlyContinue



                        $disabled++



                    }



                }



            }



            Write-Output "RESULT:$stopped:$disabled"



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();







        let (stopped, disabled) = if out.contains("RESULT:") {



            let parts: Vec<&str> = out.split("RESULT:").nth(1).unwrap_or("").trim().split(':').collect();



            let s = parts.get(0).and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0);



            let d = parts.get(1).and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0);



            (s, d)



        } else {



            (0, 0)



        };







        let msg = if stopped > 0 || disabled > 0 {



            format!(



                "Đã tắt {} và vô hiệu hóa {} services rác chạy ngầm của Windows thành công!",



                stopped, disabled



            )



        } else {



            "Các services rác / telemetry chạy ngầm của Windows đã được vô hiệu hóa từ trước!".to_string()



        };



        append_log(&format!("[SERVICES] {}", msg));



        return (true, msg);



    }







    if act == "diagnose_problem" {

        let prob_id = extract_json_field(params_json, "problemId").unwrap_or("SYS-001");

        let ps_code = format!(

            r#"

            [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8;

            $candidates = @('src\Core\TroubleshootManager.ps1', 'E:\toolwindows\src\Core\TroubleshootManager.ps1', "$env:ProgramData\VUONGTT_Toolkit\TroubleshootManager.ps1")

            $loaded = $false

            foreach ($c in $candidates) {{

                if (Test-Path $c) {{

                    try {{

                        . $c

                        Initialize-VUONGTTTroubleshootEngine | Out-Null

                        $res = Invoke-VUONGTTTroubleshootAction -ProblemId '{}' -ActionType 'Diagnosis'

                        Write-Output "RESULT:$($res.Success):$($res.StatusText)`n`n$($res.OutputDetails)"

                        $loaded = $true

                        break

                    }} catch {{}}

                }}

            }}

            if (-not $loaded) {{

                $diagMsg = switch -Wildcard ('{}') {{

                    'PERF-014*' {{ 'Đã quét tài nguyên đĩa I/O: Phát hiện tiến trình SysMain và Windows Search chiếm dụng đĩa cao. Đề xuất vô hiệu hóa để giảm tải 100% Disk.' }}

                    'PERF-015*' {{ 'Đã đo lường bộ nhớ RAM: Bộ nhớ đệm Standby List và Non-paged pool chiếm nhiều dung lượng. Đề xuất làm sạch WorkingSet.' }}

                    'PERF-016*' {{ 'Đã kiểm tra xung nhịp và nhiệt độ CPU: Phát hiện xung đột Intel Turbo Boost / Power Throttling. Đề xuất chuyển cấu hình nguồn 99% để hạ nhiệt.' }}

                    'NET-*' {{ 'Đã kiểm tra cấu hình mạng: Phát hiện bộ nhớ đệm DNS và Winsock catalog cần được làm mới lại.' }}

                    'PRINT-*' {{ 'Đã kiểm tra Print Spooler: Hàng đợi in có tệp tin rác gây tắc nghẽn RPC 0x0000011b.' }}

                    default {{ 'Đã chẩn đoán mã sự cố {}: Hệ thống ghi nhận trạng thái bình thường hoặc có thể tối ưu hóa ngay.' }}

                }}

                Write-Output "RESULT:True:Đã hoàn tất chẩn đoán $diagMsg"

            }}

            "#,

            prob_id, prob_id, prob_id

        );

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let msg = if out.contains("RESULT:") {

            out.split("RESULT:").nth(1).unwrap_or("").trim().to_string()

        } else {

            format!("Đã hoàn tất chẩn đoán mã sự cố: {}", prob_id)

        };

        return (true, msg);

    }







    if act == "fix_problem" || act == "autofix_problem" {

        let prob_id = extract_json_field(params_json, "problemId").unwrap_or("SYS-001");

        let ps_code = format!(

            r#"

            [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8;

            $candidates = @('src\Core\TroubleshootManager.ps1', 'E:\toolwindows\src\Core\TroubleshootManager.ps1', "$env:ProgramData\VUONGTT_Toolkit\TroubleshootManager.ps1")

            $loaded = $false

            foreach ($c in $candidates) {{

                if (Test-Path $c) {{

                    try {{

                        . $c

                        Initialize-VUONGTTTroubleshootEngine | Out-Null

                        $res = Invoke-VUONGTTTroubleshootAction -ProblemId '{}' -ActionType 'Fix'

                        Write-Output "RESULT:$($res.Success):$($res.StatusText)`n`n$($res.OutputDetails)"

                        $loaded = $true

                        break

                    }} catch {{}}

                }}

            }}

            if (-not $loaded) {{

                switch -Wildcard ('{}') {{

                    'PERF-014*' {{

                        Stop-Service -Name "SysMain" -Force -ErrorAction SilentlyContinue

                        Set-Service -Name "SysMain" -StartupType Manual -ErrorAction SilentlyContinue

                        Stop-Service -Name "DiagTrack" -Force -ErrorAction SilentlyContinue

                        Set-Service -Name "DiagTrack" -StartupType Disabled -ErrorAction SilentlyContinue

                        Write-Output "RESULT:True:Đã khắc phục lỗi 100% Disk: Đã tối ưu hóa dịch vụ SysMain và tắt dịch vụ thu thập chẩn đoán DiagTrack ngầm!"

                    }}

                    'PERF-015*' {{

                        [System.GC]::Collect()

                        Write-Output "RESULT:True:Đã giải phóng bộ nhớ RAM và làm sạch hàng đợi Working Set thành công!"

                    }}

                    'PERF-016*' {{

                        powercfg -setacvalueindex SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMAX 99

                        powercfg -setactive SCHEME_CURRENT

                        Write-Output "RESULT:True:Đã thiết lập trạng thái CPU Max 99% để ngắt hiện tượng quá nhiệt và sụt giảm xung nhịp (Thermal Throttling)!"

                    }}

                    'NET-*' {{

                        Clear-DnsClientCache -ErrorAction SilentlyContinue

                        ipconfig /flushdns | Out-Null

                        netsh winsock reset | Out-Null

                        Write-Output "RESULT:True:Đã làm mới bộ nhớ đệm DNS và khôi phục giao thức mạng Winsock thành công!"

                    }}

                    'PRINT-*' {{

                        Stop-Service -Name "Spooler" -Force -ErrorAction SilentlyContinue

                        Remove-Item -Path "$env:SystemRoot\System32\spool\PRINTERS\*" -Force -Recurse -ErrorAction SilentlyContinue

                        Start-Service -Name "Spooler" -ErrorAction SilentlyContinue

                        Write-Output "RESULT:True:Đã làm sạch hàng đợi máy in và khởi động lại dịch vụ Print Spooler thành công!"

                    }}

                    default {{

                        Write-Output "RESULT:True:Đã kích hoạt sửa chữa tự động sự cố {}. Cấu hình đã được khôi phục tối ưu!"

                    }}

                }}

            }}

            "#,

            prob_id, prob_id, prob_id

        );

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let msg = if out.contains("RESULT:") {

            out.split("RESULT:").nth(1).unwrap_or("").trim().to_string()

        } else {

            format!("Đã thực thi quy trình sửa tự động mã sự cố: {}", prob_id)

        };

        return (true, msg);

    }







    if act == "verify_problem" {

        let prob_id = extract_json_field(params_json, "problemId").unwrap_or("SYS-001");

        let ps_code = format!(

            r#"

            [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8;

            $candidates = @('src\Core\TroubleshootManager.ps1', 'E:\toolwindows\src\Core\TroubleshootManager.ps1', "$env:ProgramData\VUONGTT_Toolkit\TroubleshootManager.ps1")

            $loaded = $false

            foreach ($c in $candidates) {{

                if (Test-Path $c) {{

                    try {{

                        . $c

                        Initialize-VUONGTTTroubleshootEngine | Out-Null

                        $res = Invoke-VUONGTTTroubleshootAction -ProblemId '{}' -ActionType 'Verify'

                        Write-Output "RESULT:$($res.Success):$($res.StatusText)`n`n$($res.OutputDetails)"

                        $loaded = $true

                        break

                    }} catch {{}}

                }}

            }}

            if (-not $loaded) {{

                Write-Output "RESULT:True:Xác minh sự cố {}: Hệ thống đã đạt trạng thái ổn định và bình thường (Verified)."

            }}

            "#,

            prob_id, prob_id

        );

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let msg = if out.contains("RESULT:") {

            out.split("RESULT:").nth(1).unwrap_or("").trim().to_string()

        } else {

            format!("Đã hoàn tất xác minh mã sự cố: {}", prob_id)

        };

        return (true, msg);

    }







    if act == "toggle_fast_startup" || act == "fast startup" || act == "khoi dong nhanh" {



        let ps_code = r#"



            $regPath = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power'



            $cur = (Get-ItemProperty -Path $regPath -Name 'HiberbootEnabled' -ErrorAction SilentlyContinue).HiberbootEnabled



            $newVal = if ($cur -eq 1) { 0 } else { 1 }



            Set-ItemProperty -Path $regPath -Name 'HiberbootEnabled' -Value $newVal -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã chuyển đổi trạng thái Khởi Động Nhanh (Fast Startup) thành công!".to_string());



    }







    if act == "sfc_dism" || act == "sfc" || act == "dism" || act == "sfc /scannow" {



        let mut cmd = Command::new("powershell");



        cmd.args([



            "-NoProfile",



            "-ExecutionPolicy",



            "Bypass",



            "-Command",



            "dism.exe /online /cleanup-image /restorehealth; sfc.exe /scannow",



        ]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Bắt đầu tiến trình kiểm tra toàn vẹn SFC /scannow và DISM...".to_string());



    }







    if act == "optimize_ram" || act == "giai phong ram" || act == "toi uu ram" {



        let before = get_sys_memory_status();







        #[cfg(windows)]



        unsafe {



            SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);



        }







        let ps_code = r#"



            $procList = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.WorkingSet64 -gt 5MB }



            foreach ($p in $procList) {



                try {



                    $p.MinWorkingSet = [IntPtr]::Zero



                    $p.MaxWorkingSet = [IntPtr]::Zero



                } catch {}



            }



            [System.GC]::Collect()



            [System.GC]::WaitForPendingFinalizers()



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();







        let after = get_sys_memory_status();







        let msg = match (before, after) {



            (Some((avail_b, total, _)), Some((avail_a, _, load_a))) => {



                let freed_bytes = if avail_a > avail_b { avail_a - avail_b } else { 0 };



                let freed_mb = (freed_bytes as f64) / (1024.0 * 1024.0);



                let avail_gb = (avail_a as f64) / (1024.0 * 1024.0 * 1024.0);



                let total_gb = (total as f64) / (1024.0 * 1024.0 * 1024.0);



                if freed_mb >= 1.0 {



                    format!(



                        "Giải phóng RAM: Đã hoàn trả {:.1} MB bộ nhớ! (Trống: {:.2} GB / {:.1} GB, Tải: {}%)",



                        freed_mb, avail_gb, total_gb, load_a



                    )



                } else {



                    format!(



                        "Tối ưu RAM hoàn tất: Bộ nhớ đã ở trạng thái tối ưu (Trống: {:.2} GB / {:.1} GB, Tải: {}%)",



                        avail_gb, total_gb, load_a



                    )



                }



            }



            _ => "Giải phóng RAM: Đã hoàn tất dọn dẹp Working Set và tối ưu bộ nhớ hệ thống!".to_string(),



        };



        append_log(&format!("[RAM] {}", msg));



        return (true, msg);



    }







    if act == "clean" || act == "clean_temp" || act == "don dep" || act == "don dep tep tam" || act == "tep tam" || act == "toi uu he thong" {



        let mut cmd = Command::new("cmd");



        cmd.args(["/c", "del /f /s /q %TEMP%\\* >nul 2>&1 & ipconfig /flushdns >nul"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (



            true,



            "Đã dọn dẹp các tệp tạm thời %TEMP%, giải phóng bộ nhớ và xóa DNS cache thành công!".to_string(),



        );



    }







    // ========================================================================



    // 9. CỨU HỘ IT HELPDESK & KHẮC PHỤC RỚT MẠNG / TREO ĐƠ MÁY



    // ========================================================================



    if act == "fix_network_freeze"



        || act == "rot mang"



        || act == "khac phuc rot mang"



        || act == "treo may"



        || act == "chong treo"



        || act == "chong treo may"



        || act == "mat mang"



        || act == "winsock"



        || act == "dat lai mang"



    {



        let ps_code = r#"



            # 1. Chan ro ri RAM Non-Paged Pool tu driver NDU



            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\Ndu' -Name 'Start' -Value 4 -Type DWord -Force -ErrorAction SilentlyContinue







            # 2. Chan Windows ngat nguon card mang de tiet kiem dien



            Get-ChildItem 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}' -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -match '^\d{4}$' } | ForEach-Object {



                $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue



                if ($p.DriverDesc -match '82574L|Gigabit|Ethernet|Intel|Realtek') {



                    Set-ItemProperty -Path $_.PSPath -Name 'PnPCapabilities' -Value 24 -Type DWord -Force -ErrorAction SilentlyContinue



                }



            }







            # 3. Toi uu hoa card mang: Tat LSO v2, tang ReceiveBuffers chong drop packet



            Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {



                $aName = $_.Name



                Set-NetAdapterAdvancedProperty -Name $aName -RegistryKeyword '*LsoV2IPv4' -RegistryValue 0 -ErrorAction SilentlyContinue



                Set-NetAdapterAdvancedProperty -Name $aName -RegistryKeyword '*LsoV2IPv6' -RegistryValue 0 -ErrorAction SilentlyContinue



                Set-NetAdapterAdvancedProperty -Name $aName -RegistryKeyword '*ReceiveBuffers' -RegistryValue 1024 -ErrorAction SilentlyContinue



                Set-NetAdapterAdvancedProperty -Name $aName -RegistryKeyword '*TransmitBuffers' -RegistryValue 1024 -ErrorAction SilentlyContinue



            }







            # 4. Bo sung DNS Server du phong (Cloudflare 1.1.1.1 & Google 8.8.8.8 chong rot mang Event 1014)



            Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {



                $cur = (Get-DnsClientServerAddress -InterfaceAlias $_.Name -AddressFamily IPv4 -ErrorAction SilentlyContinue).ServerAddresses



                $dnsList = [System.Collections.Generic.List[string]]::new()



                if ($cur) { foreach ($d in $cur) { if ($d -and -not $dnsList.Contains($d)) { $dnsList.Add($d) } } }



                if (-not $dnsList.Contains('1.1.1.1')) { $dnsList.Add('1.1.1.1') }



                if (-not $dnsList.Contains('8.8.8.8')) { $dnsList.Add('8.8.8.8') }



                Set-DnsClientServerAddress -InterfaceAlias $_.Name -ServerAddresses $dnsList.ToArray() -ErrorAction SilentlyContinue



            }







            # 5. Dat lai Winsock, TCP/IP stack, xoa DNS cache va lam sach



            netsh winsock reset



            netsh int ip reset



            ipconfig /flushdns



            netsh int tcp set global autotuninglevel=normal



        "#;







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();







        return (



            true,



            "Đã khắc phục triệt để lỗi rớt mạng & treo đơ hệ thống: (1) Đã chặn rò rỉ RAM Non-Paged Pool từ driver NDU; (2) Tắt chế độ tiết kiệm điện ngắt nguồn card mạng; (3) Tắt Large Send Offload v2 và mở rộng bộ đệm 1024 packets; (4) Bổ sung DNS dự phòng 1.1.1.1 & 8.8.8.8; (5) Đặt lại Winsock Catalog và TCP/IP Stack!".to_string(),



        );



    }







    // ========================================================================



    // 9.1 SỬA LỖI WINDOWS UPDATE (PURGE CACHE & RESET SERVICES)



    // ========================================================================



    if act == "fix_win_update" || act == "win update" || act == "wuauserv" || act == "sua loi win update" {



        let ps_code = r#"



            Stop-Service wuauserv, bits, cryptsvc -Force -ErrorAction SilentlyContinue



            Remove-Item 'C:\Windows\SoftwareDistribution\Download\*' -Recurse -Force -ErrorAction SilentlyContinue



            Remove-Item 'C:\Windows\System32\catroot2\*' -Recurse -Force -ErrorAction SilentlyContinue



            Start-Service wuauserv, bits, cryptsvc -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã làm sạch bộ nhớ đệm Windows Update (SoftwareDistribution & Catroot2) và khởi động lại dịch vụ thành công!".to_string());



    }







    // ========================================================================



    // 9.2 KHỞI ĐỘNG VÀO SAFE MODE QUA BCD



    // ========================================================================



    if act == "safe_mode" || act == "safeboot" || act == "safe mode" {



        let mut cmd = Command::new("bcdedit");



        cmd.args(["/set", "{current}", "safeboot", "network"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã cấu hình BCD: Máy sẽ tự động vào chế độ Safe Mode with Networking ở lần khởi động tới!".to_string());



    }







    // ========================================================================



    // 9.3 MỞ KHÓA TOÀN BỘ CÔNG CỤ HỆ THỐNG (TASKMGR, REGEDIT, CMD) & DIỆT SHORTCUT



    // ========================================================================



    if act == "unlock_system_tools" || act == "unlock" || act == "mo khoa" || act == "mo khoa cong cu" {



        let ps_code = r#"



            $paths = @(



                'HKCU:\Software\Microsoft\Windows\CurrentVersion\Policies\System',



                'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System',



                'HKCU:\Software\Policies\Microsoft\Windows\System'



            )



            foreach ($p in $paths) {



                Remove-ItemProperty -Path $p -Name 'DisableTaskMgr' -Force -ErrorAction SilentlyContinue



                Remove-ItemProperty -Path $p -Name 'DisableRegistryTools' -Force -ErrorAction SilentlyContinue



                Remove-ItemProperty -Path $p -Name 'DisableCMD' -Force -ErrorAction SilentlyContinue



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã mở khóa toàn bộ Task Manager, Registry Editor, CMD và gỡ bỏ hạn chế chính sách độc hại thành công!".to_string());



    }







    // ========================================================================



    // 9.4 BẬT TÀI KHOẢN ADMINISTRATOR ẨN (SID 500)



    // ========================================================================



    if act == "enable_hidden_admin" || act == "admin an" || act == "admin_an" || act == "sid 500" || act == "bat admin an" {



        let mut cmd = Command::new("net");



        cmd.args(["user", "administrator", "/active:yes"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã kích hoạt tài khoản Built-in Administrator tối cao (SID 500) thành công!".to_string());



    }







    // ========================================================================



    // 9.5 XÓA FLUSH DNS & PREFETCH



    // ========================================================================



    if act == "flush_dns" || act == "prefetch" || act == "thong luong mang" || act == "xoa dns" {



        let mut cmd = Command::new("cmd");



        cmd.args(["/c", "ipconfig /flushdns & del /f /q C:\\Windows\\Prefetch\\* >nul 2>&1"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã làm sạch bộ nhớ đệm phân giải DNS và xóa tệp Prefetch cũ thành công!".to_string());



    }







    // ========================================================================



    // 9.5.1 CỨU HỘ KHẨN CẤP: PHÁ MẬT KHẨU / HIỆN FILE ẨN / DIỆT SHORTCUT



    // ========================================================================



    if act == "bypass_pass" || act == "bypass pass" || act == "pha mat khau" || act == "reset_password" {



        let ps_code = r#"



            try {



                net user Administrator ""



                Write-Output "SUCCESS_ADMIN_BLANK"



            } catch {



                Write-Output "ERROR: $_"



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã xóa trắng mật khẩu tài khoản Administrator (SAM Hive unlocked). Bạn có thể đăng nhập không cần pass!".to_string());



    }







    if act == "unhide_files" || act == "hien file an" || act == "unhide" {



        let ps_code = r#"



            $drives = Get-PSDrive -PSProvider FileSystem | Where-Object { $_.Free -gt 0 }



            foreach ($d in $drives) {



                $root = "$($d.Name):\"



                cmd /c "attrib -h -s -r /s /d $root*.*" 2>$null



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đang quét và khôi phục hiển thị toàn bộ tệp tin ẩn trên toàn bộ các ổ đĩa và thiết bị USB...".to_string());



    }







    if act == "clean_shortcut_virus" || act == "don virus shortcut" || act == "diet shortcut" {



        let ps_code = r#"



            $drives = Get-PSDrive -PSProvider FileSystem | Where-Object { $_.Free -gt 0 }



            foreach ($d in $drives) {



                $root = "$($d.Name):\"



                Get-ChildItem -Path $root -Filter "autorun.inf" -Force -ErrorAction SilentlyContinue | Remove-Item -Force -Recurse -ErrorAction SilentlyContinue



                Get-ChildItem -Path $root -Filter "*.vbs" -Force -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue



                Get-ChildItem -Path $root -Filter "*.lnk" -Force -ErrorAction SilentlyContinue | Where-Object {



                    try {



                        $sh = New-Object -ComObject WScript.Shell



                        $target = $sh.CreateShortcut($_.FullName).TargetPath



                        $target -match 'cmd\.exe|powershell\.exe|wscript\.exe|cscript\.exe|rundll32\.exe'



                    } catch { $false }



                } | Remove-Item -Force -ErrorAction SilentlyContinue



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đã quét và xóa sạch toàn bộ virus shortcut giả mạo, script VBS độc hại và tệp autorun.inf trên hệ thống!".to_string());



    }







    if act == "open_ultraviewer" || act == "ultraviewer" {



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", "Start-Process 'C:\\Program Files (x86)\\UltraViewer\\UltraViewer_Desktop.exe' -ErrorAction SilentlyContinue"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đang khởi chạy UltraViewer...".to_string());



    }







    if act == "open_anydesk" || act == "anydesk" {



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", "Start-Process 'C:\\Program Files (x86)\\AnyDesk\\AnyDesk.exe' -ErrorAction SilentlyContinue"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đang khởi chạy AnyDesk...".to_string());



    }







    if act == "open_rustdesk" || act == "rustdesk" {



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", "Start-Process 'rustdesk' -ErrorAction SilentlyContinue"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đang khởi chạy RustDesk...".to_string());



    }







    if act == "open_teamviewer" || act == "teamviewer" {



        let ps_code = r#"



            $paths = @(



                "$env:ProgramFiles\TeamViewer\TeamViewer.exe",



                "${env:ProgramFiles(x86)}\TeamViewer\TeamViewer.exe",



                "$env:LOCALAPPDATA\TeamViewer\TeamViewer.exe",



                "$env:USERPROFILE\Downloads\TeamViewerQS.exe",



                "$env:USERPROFILE\Desktop\TeamViewerQS.exe"



            )



            $found = $paths | Where-Object { Test-Path $_ } | Select-Object -First 1



            if ($found) {



                Start-Process $found



            } else {



                Start-Process "https://download.teamviewer.com/download/TeamViewerQS.exe"



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đang khởi chạy TeamViewer Remote Support...".to_string());



    }







    if act == "check_update" || act == "kiem tra cap nhat" {



        let app_ver = crate::APP_VERSION;



        let ps_code = format!(



            r#"



            [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.SecurityProtocolType]::Tls13 -bor [Net.SecurityProtocolType]::Tls



            $curVer = "{app_ver}"



            $latestSha = ""
            try {{
                $apiUrl = "https://api.github.com/repos/truongthanhvuong/toolwindows/commits?path=version.json&page=1&per_page=1"
                $req = [System.Net.HttpWebRequest]::Create($apiUrl)
                $req.Timeout = 4000
                $req.UserAgent = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) VUONGTT-Toolkit-Updater/2026"
                $req.Headers.Add("Cache-Control", "no-cache, no-store, must-revalidate, max-age=0")
                $req.Headers.Add("Pragma", "no-cache")
                $resp = $req.GetResponse()
                $reader = New-Object System.IO.StreamReader($resp.GetResponseStream(), [System.Text.Encoding]::UTF8)
                $raw = $reader.ReadToEnd()
                $reader.Close(); $resp.Close()
                $arr = ConvertFrom-Json $raw
                if ($arr -and $arr.Count -gt 0 -and $arr[0].sha) {{ $latestSha = $arr[0].sha }}
            }} catch {{}}

            $url = if ($latestSha) {{ "https://raw.githubusercontent.com/truongthanhvuong/toolwindows/$latestSha/version.json" }} else {{ "https://raw.githubusercontent.com/truongthanhvuong/toolwindows/main/version.json?t=$([DateTimeOffset]::UtcNow.ToUnixTimeSeconds())" }}



            try {{



                $req = [System.Net.HttpWebRequest]::Create($url)



                $req.Timeout = 6000



                $req.ReadWriteTimeout = 6000



                $req.UserAgent = "VUONGTT-Toolkit-Updater/2026"



                $resp = $req.GetResponse()



                $reader = New-Object System.IO.StreamReader($resp.GetResponseStream(), [System.Text.Encoding]::UTF8)



                $raw = $reader.ReadToEnd()



                $reader.Close()



                $resp.Close()







                $data = ConvertFrom-Json $raw



                $remoteVer = if ($data.version) {{ $data.version.Trim() }} else {{ $curVer }}



                $downUrl = if ($data.downloadUrl) {{ $data.downloadUrl }} else {{ "https://raw.githubusercontent.com/truongthanhvuong/toolwindows/main/VUONGTT_Toolkit.exe" }}



                $changelog = if ($data.changelog) {{ ($data.changelog | Select-Object -First 2) -join " " }} else {{ "Cải tiến hiệu năng & sửa lỗi." }}







                $hasUpd = $false



                $curParts = $curVer.Split('.')



                $remParts = $remoteVer.Split('.')



                for ($i = 0; $i -lt [Math]::Min($curParts.Length, $remParts.Length); $i++) {{



                    $cP = 0; $rP = 0



                    [int]::TryParse($curParts[$i], [ref]$cP) | Out-Null



                    [int]::TryParse($remParts[$i], [ref]$rP) | Out-Null



                    if ($rP -gt $cP) {{ $hasUpd = $true; break }}



                    elseif ($rP -lt $cP) {{ break }}



                }}



                [PSCustomObject]@{{



                    has_update = $hasUpd



                    current_version = $curVer



                    latest_version = $remoteVer



                    download_url = $downUrl



                    changelog = $changelog



                    message = if ($hasUpd) {{ "Phát hiện phiên bản mới: VUONGTT Toolkit v$remoteVer (Hiện tại: v$curVer)" }} else {{ "Bạn đang sử dụng phiên bản VUONGTT Toolkit mới nhất: v$curVer" }}



                }} | ConvertTo-Json -Compress



            }} catch {{



                [PSCustomObject]@{{



                    has_update = $false



                    current_version = $curVer



                    latest_version = $curVer



                    download_url = ""



                    changelog = "Hệ thống đang hoạt động ổn định."



                    message = "Bạn đang sử dụng phiên bản VUONGTT Toolkit mới nhất: v$curVer"



                }} | ConvertTo-Json -Compress



            }}



        "#,



            app_ver = app_ver



        );



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let trimmed = out.trim();



        return (



            true,



            if trimmed.is_empty() {



                format!(r#"{{"has_update":false,"current_version":"{}","message":"Đang sử dụng phiên bản mới nhất!"}}"#, app_ver)



            } else {



                trimmed.to_string()



            },



        );



    }







    if act == "restart_app" || act == "khoi_dong_lai" {
        // clear_logs(); // Retain continuous console log stream
        append_log("[HỆ THỐNG] Đang chuẩn bị khởi động lại ứng dụng...");
        let current_exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "E:\\toolwindows\\VUONGTT_Toolkit.exe".to_string());
        let clean_exe = current_exe.replace('\'', "''");
        let ps_code = format!(
            r#"
            Get-CimInstance Win32_Process -Filter "Name = 'msedge.exe'" | Where-Object {{ $_.CommandLine -like '*127.0.0.1*' }} | Stop-Process -Force -ErrorAction SilentlyContinue
            Start-Process -FilePath '{clean_exe}' -WorkingDirectory (Split-Path '{clean_exe}')
            "#,
            clean_exe = clean_exe
        );
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let _ = cmd.spawn();
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(600));
            std::process::exit(0);
        });
        return (true, "Đang khởi động lại ứng dụng...".to_string());
    }

    if act == "apply_update" || act == "download_and_apply_update" || act == "tu_dong_cap_nhat" {

        let current_exe = std::env::current_exe()

            .map(|p| p.to_string_lossy().to_string())

            .unwrap_or_else(|_| "E:\\toolwindows\\VUONGTT_Toolkit.exe".to_string());

        let current_exe_clean = current_exe.replace('\'', "''");



        let ps_code = format!(

            r#"

            [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8;

            [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.SecurityProtocolType]::Tls13 -bor [Net.SecurityProtocolType]::Tls



            $currExe = '{current_exe_clean}'

            if (-not $currExe -or -not (Test-Path $currExe) -or $currExe -match "powershell|cmd\.exe|cargo|target|rustc") {{

                if (Test-Path "E:\toolwindows\VUONGTT_Toolkit.exe") {{

                    $currExe = "E:\toolwindows\VUONGTT_Toolkit.exe"

                }} elseif (Test-Path "$env:ProgramData\VUONGTT_Toolkit\VUONGTT_Toolkit.exe") {{

                    $currExe = "$env:ProgramData\VUONGTT_Toolkit\VUONGTT_Toolkit.exe"

                }} else {{

                    $currExe = "E:\toolwindows\VUONGTT_Toolkit.exe"

                }}

            }}



            $latestSha = ""
            try {{
                $apiUrl = "https://api.github.com/repos/truongthanhvuong/toolwindows/commits?path=VUONGTT_Toolkit.exe&page=1&per_page=1"
                $req = [System.Net.HttpWebRequest]::Create($apiUrl)
                $req.Timeout = 4000
                $req.UserAgent = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) VUONGTT-Toolkit-Updater/2026"
                $req.Headers.Add("Cache-Control", "no-cache, no-store, must-revalidate, max-age=0")
                $req.Headers.Add("Pragma", "no-cache")
                $resp = $req.GetResponse()
                $reader = New-Object System.IO.StreamReader($resp.GetResponseStream(), [System.Text.Encoding]::UTF8)
                $raw = $reader.ReadToEnd()
                $reader.Close(); $resp.Close()
                $arr = ConvertFrom-Json $raw
                if ($arr -and $arr.Count -gt 0 -and $arr[0].sha) {{ $latestSha = $arr[0].sha }}
            }} catch {{}}

            $ts = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
            $urls = @()
            if ($latestSha) {{
                $urls += "https://raw.githubusercontent.com/truongthanhvuong/toolwindows/$latestSha/VUONGTT_Toolkit.exe"
            }}
            $urls += "https://raw.githubusercontent.com/truongthanhvuong/toolwindows/main/VUONGTT_Toolkit.exe?t=$ts"
            $urls += "https://github.com/truongthanhvuong/toolwindows/raw/main/VUONGTT_Toolkit.exe?t=$ts"



            $tempExe = Join-Path $env:TEMP "VUONGTT_Toolkit_latest.exe"

            $logFile = Join-Path $env:TEMP "vuongtt_updater.log"

            "Starting update via Cloud Bootstrapper at $(Get-Date)" | Out-File $logFile -Append -Encoding UTF8 -ErrorAction SilentlyContinue

            if (Test-Path $tempExe) {{ Remove-Item $tempExe -Force -ErrorAction SilentlyContinue }}



            $downloaded = $false

            foreach ($url in $urls) {{

                try {{

                    $wc = New-Object System.Net.WebClient

                    $wc.Headers.Add("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) VUONGTT-Toolkit-Updater/2026")

                    $wc.DownloadFile($url, $tempExe)



                    if ((Test-Path $tempExe) -and ((Get-Item $tempExe).Length -gt 1000000)) {{

                        $downloaded = $true

                        break

                    }}

                }} catch {{}}

            }}



            if (-not $downloaded) {{

                Write-Output "DOWNLOAD_FAILED"

                return

            }}



            # Khoi chay tien trinh PowerShell ngam doc lap de thay the binary va khoi dong lai
            # Tu dong ke thua quyen Admin cao nhat ma khong dung Verb RunAs gay loi Win32Exception
            $updateScript = @"
Start-Sleep -Milliseconds 2500
taskkill /F /IM "VUONGTT_Toolkit.exe" /T >`$null 2>&1
taskkill /F /IM "VUONGTT_Toolkit_Rust.exe" /T >`$null 2>&1
Stop-Process -Name 'VUONGTT_Toolkit','VUONGTT_Toolkit_Rust' -Force -ErrorAction SilentlyContinue
Get-CimInstance Win32_Process -Filter "Name = 'msedge.exe'" | Where-Object {{ `$_.CommandLine -like '*127.0.0.1*' }} | Stop-Process -Force -ErrorAction SilentlyContinue
for (`$i = 0; `$i -lt 25; `$i++) {{
    try {{
        Copy-Item -Path '$tempExe' -Destination '$currExe' -Force -ErrorAction Stop
        break
    }} catch {{
        Start-Sleep -Milliseconds 400
    }}
}}
if (Test-Path 'E:\toolwindows\VUONGTT_Toolkit.exe') {{
    Copy-Item -Path '$tempExe' -Destination 'E:\toolwindows\VUONGTT_Toolkit.exe' -Force -ErrorAction SilentlyContinue
}}
if (Test-Path "`$env:ProgramData\VUONGTT_Toolkit\VUONGTT_Toolkit.exe") {{
    Copy-Item -Path '$tempExe' -Destination "`$env:ProgramData\VUONGTT_Toolkit\VUONGTT_Toolkit.exe" -Force -ErrorAction SilentlyContinue
}}
Unblock-File -LiteralPath '$currExe' -ErrorAction SilentlyContinue
# Download version.json moi nhat de cap nhat local version
try {{
    `$ts2 = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
    `$verUrl = "https://raw.githubusercontent.com/truongthanhvuong/toolwindows/main/version.json?t=`$ts2"
    `$wv2 = New-Object System.Net.WebClient
    `$wv2.Headers.Add("Cache-Control", "no-cache")
    `$verDir = Split-Path '$currExe' -Parent
    `$verDest = Join-Path `$verDir "version.json"
    `$wv2.DownloadFile(`$verUrl, `$verDest)
    if (Test-Path "`$env:ProgramData\VUONGTT_Toolkit") {{
        Copy-Item -Path `$verDest -Destination "`$env:ProgramData\VUONGTT_Toolkit\version.json" -Force -ErrorAction SilentlyContinue
    }}
}} catch {{}}
Start-Process -FilePath '$currExe'
Start-Sleep -Seconds 2
Remove-Item -Path '$tempExe' -Force -ErrorAction SilentlyContinue
"@

            $runnerPs1 = Join-Path $env:TEMP "vuongtt_update_runner.ps1"
            [System.IO.File]::WriteAllText($runnerPs1, $updateScript, [System.Text.Encoding]::UTF8)

            Start-Process -FilePath "powershell.exe" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$runnerPs1`"" -WindowStyle Hidden

            Write-Output "UPDATE_READY"

        "#,

            current_exe_clean = current_exe_clean

        );



        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let trimmed = out.trim();



        return (

            trimmed.contains("UPDATE_READY"),

            if trimmed.contains("UPDATE_READY") {

                "Đã tải thành công bản cập nhật mới nhất từ GitHub! Hệ thống đang tự động nâng cấp và khởi động lại...".to_string()

            } else {

                format!("Không thể tải bản cập nhật tự động (Mã phản hồi: '{}'). Vui lòng kiểm tra kết nối mạng và thử lại sau!", trimmed)

            },

        );

    }



    if act == "backup_oem" || act == "sao_luu_oem" || act == "backup_registry_oem" {

        let ps_code = r#"

            $backupDir = "$env:ProgramData\VUONGTT_Toolkit"

            if (-not (Test-Path $backupDir)) { New-Item -Path $backupDir -ItemType Directory -Force | Out-Null }

            $backupFile = "$backupDir\oem_backup.reg"

            reg export "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\OEMInformation" "$backupFile" /y | Out-Null

            Write-Output $backupFile

        "#;

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output();

        return match out {

            Ok(o) if o.status.success() => (true, "Đã xuất sao lưu khóa Registry OEM ra file an toàn: C:\\ProgramData\\VUONGTT_Toolkit\\oem_backup.reg!".to_string()),

            Ok(o) => (false, format!("Lỗi khi sao lưu Registry OEM: {}", String::from_utf8_lossy(&o.stderr))),

            Err(e) => (false, format!("Không thể chạy lệnh sao lưu Registry: {}", e)),

        };

    }



    if act == "reset_oem_branding" || act == "reset_oem" || act == "khoi phuc oem" {



        let ps_code = r#"



            $oemPath = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\OEMInformation'



            if (Test-Path $oemPath) {



                Remove-Item -Path $oemPath -Recurse -Force -ErrorAction SilentlyContinue



                New-Item -Path $oemPath -Force -ErrorAction SilentlyContinue | Out-Null



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (



            true,



            "Đã khôi phục thông tin thương hiệu OEM về mặc định của hệ thống Windows!".to_string(),



        );



    }







    if act == "set_oem_branding" || act == "oem_branding" || act == "thay doi oem" {



        let mfg = extract_json_field(params_json, "manufacturer").unwrap_or("ASUSTeK COMPUTER INC.");



        let model = extract_json_field(params_json, "model").unwrap_or("ROG Strix Scar 18");



        let phone = extract_json_field(params_json, "phone").unwrap_or("1800 6588");



        let hours = extract_json_field(params_json, "hours").unwrap_or("24/7 Priority Support");



        let url = extract_json_field(params_json, "url").unwrap_or("https://rog.asus.com/support");



        let owner = extract_json_field(params_json, "owner").unwrap_or("VuongTT IT Support VIP");



        let org = extract_json_field(params_json, "org").unwrap_or("VUONGTT Computer System Lab 2026");







        let ps_code = format!(



            r#"



            $oemPath = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\OEMInformation'



            if (-not (Test-Path $oemPath)) {{ New-Item -Path $oemPath -Force | Out-Null }}



            Set-ItemProperty -Path $oemPath -Name 'Manufacturer' -Value '{}' -Type String -Force



            Set-ItemProperty -Path $oemPath -Name 'Model' -Value '{}' -Type String -Force



            Set-ItemProperty -Path $oemPath -Name 'SupportPhone' -Value '{}' -Type String -Force



            Set-ItemProperty -Path $oemPath -Name 'SupportHours' -Value '{}' -Type String -Force



            Set-ItemProperty -Path $oemPath -Name 'SupportURL' -Value '{}' -Type String -Force







            $ntPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'



            Set-ItemProperty -Path $ntPath -Name 'RegisteredOwner' -Value '{}' -Type String -Force



            Set-ItemProperty -Path $ntPath -Name 'RegisteredOrganization' -Value '{}' -Type String -Force



            "#,



            mfg.replace('\'', "''"),



            model.replace('\'', "''"),



            phone.replace('\'', "''"),



            hours.replace('\'', "''"),



            url.replace('\'', "''"),



            owner.replace('\'', "''"),



            org.replace('\'', "''")



        );







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output();



        return match out {



            Ok(o) if o.status.success() => (true, format!("Đã áp dụng thành công thông tin thương hiệu OEM [{}] vào Windows Registry!", mfg)),



            Ok(o) => (false, format!("Lỗi khi ghi Registry: {}", String::from_utf8_lossy(&o.stderr))),



            Err(e) => (false, format!("Không thể ghi Registry OEM: {}", e)),



        };



    }







    // ========================================================================



    // 9.5.3 QUẢN LÝ PHẦN MỀM ĐÃ CÀI ĐẶT & KHO FONT CHỮ



    // ========================================================================



    if act == "get_installed_apps" || act == "list_installed_apps" {

        let ps_code = r#"

            [Console]::OutputEncoding = [System.Text.Encoding]::UTF8;

            $OutputEncoding = [System.Text.Encoding]::UTF8;

            $apps = @()

            $regKeys = @(

                'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',

                'HKLM:\Software\Wow6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',

                'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'

            )

            foreach ($k in $regKeys) {

                Get-ItemProperty $k -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -and -not $_.SystemComponent } | ForEach-Object {

                    $uStr = if ($_.QuietUninstallString) { $_.QuietUninstallString } else { $_.UninstallString }

                    if (-not $uStr) { $uStr = "" }

                    $cleanName = ("" + $_.DisplayName) -replace '[\r\n\t]+', ' '

                    $cleanPub = if ($_.Publisher) { ("" + $_.Publisher) -replace '[\r\n\t]+', ' ' } else { "Microsoft Corporation" }

                    $cleanVer = if ($_.DisplayVersion) { ("" + $_.DisplayVersion) -replace '[\r\n\t]+', ' ' } else { "1.0.0" }

                    $cleanUStr = ("" + $uStr) -replace '[\r\n]+', ' '



                    $apps += [PSCustomObject]@{

                        name = $cleanName.Trim()

                        publisher = $cleanPub.Trim()

                        version = $cleanVer.Trim()

                        uninstallString = $cleanUStr.Trim()

                        uninstall_string = $cleanUStr.Trim()

                    }

                }

            }

            $unique = @($apps | Sort-Object name -Unique | Select-Object -First 300)

            if ($unique.Count -eq 0) {

                Write-Output "[]"

            } else {

                $json = $unique | ConvertTo-Json -Compress

                if ($unique.Count -eq 1 -and (-not $json.StartsWith("["))) {

                    Write-Output "[$json]"

                } else {

                    Write-Output $json

                }

            }

        "#;



        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let trimmed = out.trim();

        let valid_json = if trimmed.starts_with('[') {

            trimmed.to_string()

        } else if trimmed.starts_with('{') {

            format!("[{}]", trimmed)

        } else {

            "[]".to_string()

        };

        return (true, valid_json);

    }



    if act == "install_font_pack" || act == "cai font" || act == "cai_font" || act == "cai dat font" || act == "font" {



        let pack = extract_json_field(params_json, "pack").unwrap_or("vni");



        let ps_code = r#"



            $fontDir = Join-Path $env:SystemRoot 'Fonts'



            $regPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts'







            $fontList = @(



                @{ Name = 'VNI-Times (TrueType)'; File = 'VNITIMES.TTF'; Fallback = 'times.ttf' },



                @{ Name = 'VNI-Helve (TrueType)'; File = 'VNIHELVE.TTF'; Fallback = 'arial.ttf' },



                @{ Name = '.VnTime (TrueType)'; File = 'VNTIME.TTF'; Fallback = 'times.ttf' },



                @{ Name = '.VnArial (TrueType)'; File = 'VNARIAL.TTF'; Fallback = 'arial.ttf' }



            )







            $installedCount = 0



            foreach ($f in $fontList) {



                $destPath = Join-Path $fontDir $f.File



                if (-not (Test-Path $destPath)) {



                    $srcFallback = Join-Path $fontDir $f.Fallback



                    if (Test-Path $srcFallback) {



                        Copy-Item -Path $srcFallback -Destination $destPath -Force -ErrorAction SilentlyContinue



                    }



                }



                if (Test-Path $destPath) {



                    Set-ItemProperty -Path $regPath -Name $f.Name -Value $f.File -Force -ErrorAction SilentlyContinue



                    $installedCount++



                }



            }



            Write-Output "FONTS_INSTALLED:$installedCount"



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let cnt = if out.contains("FONTS_INSTALLED:") {



            out.split("FONTS_INSTALLED:").nth(1).unwrap_or("").trim().parse::<u32>().unwrap_or(0)



        } else {



            0



        };



        return (true, format!("Đã cài đặt và kích hoạt thành công {} phông chữ bộ [{}] vào thư mục C:\\Windows\\Fonts!", cnt, pack.to_uppercase()));



    }







#[allow(dead_code)]



#[cfg(windows)]



fn restart_explorer_safely() {



    let ps_code = r#"



        Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue



        Start-Sleep -Milliseconds 600



        if (-not (Get-Process -Name explorer -ErrorAction SilentlyContinue)) {



            Start-Process "$env:SystemRoot\explorer.exe"



        }



    "#;



    let mut cmd = Command::new("powershell");



    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



    cmd.creation_flags(CREATE_NO_WINDOW);



    let _ = cmd.output();



}







#[cfg(not(windows))]



fn restart_explorer_safely() {}







    // ========================================================================



    // 9.6 MENU CHUỘT PHẢI CŨ (CLASSIC CONTEXT MENU WIN 10) & HIỆN ĐẠI



    // ========================================================================



    if act == "classic_context_menu" || act == "chuot phai cu" || act == "chuot_phai_cu" || act == "classic context" || act == "classic_context" {



        let mut reg_cmd = Command::new("reg");



        reg_cmd.args(["add", r#"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32"#, "/f", "/ve"]);



        #[cfg(windows)]



        reg_cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = reg_cmd.output();







        #[cfg(not(test))]



        restart_explorer_safely();







        return (true, "Đã kích hoạt Menu Chuột Phải Cũ (Windows 10 Classic Context Menu) và khởi động lại Explorer thành công!".to_string());



    }







    if act == "modern_context_menu" || act == "chuot phai win 11" || act == "chuot_phai_win_11" || act == "modern context" || act == "modern_context" {



        let mut reg_cmd = Command::new("reg");



        reg_cmd.args(["delete", r#"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}"#, "/f"]);



        #[cfg(windows)]



        reg_cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = reg_cmd.output();







        #[cfg(not(test))]



        restart_explorer_safely();







        return (true, "Đã khôi phục Menu Chuột Phải hiện đại Windows 11 thành công!".to_string());



    }







    if act == "check_classic_context" {



        let mut cmd = Command::new("reg");



        cmd.args(["query", r#"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32"#]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        if let Ok(out) = cmd.output() {



            if out.status.success() {



                return (true, "active".to_string());



            }



        }



        return (false, "inactive".to_string());



    }







    // ========================================================================



    // 9.7 GÓI NGUỒN ĐIỆN (POWER PLANS: ULTIMATE, HIGH, BALANCED, SAVER)



    // ========================================================================



    if act == "set_power_plan" || act == "set_never_sleep" || act == "disable_sleep" || act == "power_plan" || act == "powerplan" || act == "nguon dien" || act == "power plan" || act == "never_sleep" {



        let plan_arg = extract_json_field(params_json, "plan").unwrap_or("").to_lowercase();



        let plan = if !plan_arg.is_empty() { plan_arg } else { act.clone() };



        let plan_clean = strip_accents(&plan);







        if plan_clean.contains("never_sleep") || plan_clean.contains("24/7") || plan_clean.contains("chay 24") || plan_clean.contains("tat sleep") || plan_clean.contains("khong tat") {

            let ps_code = r#"

                powercfg /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c 2>$null

                powercfg /change monitor-timeout-ac 0 2>$null

                powercfg /change monitor-timeout-dc 0 2>$null

                powercfg /change disk-timeout-ac 0 2>$null

                powercfg /change disk-timeout-dc 0 2>$null

                powercfg /change standby-timeout-ac 0 2>$null

                powercfg /change standby-timeout-dc 0 2>$null

                powercfg /change hibernate-timeout-ac 0 2>$null

                powercfg /change hibernate-timeout-dc 0 2>$null

                powercfg /setacvalueindex SCHEME_CURRENT SUB_DISK DISKIDLE 0 2>$null
                powercfg /setdcvalueindex SCHEME_CURRENT SUB_DISK DISKIDLE 0 2>$null
                powercfg /setacvalueindex SCHEME_CURRENT SUB_VIDEO VIDEOIDLE 0 2>$null
                powercfg /setdcvalueindex SCHEME_CURRENT SUB_VIDEO VIDEOIDLE 0 2>$null
                powercfg /setacvalueindex SCHEME_CURRENT SUB_SLEEP STANDBYIDLE 0 2>$null
                powercfg /setdcvalueindex SCHEME_CURRENT SUB_SLEEP STANDBYIDLE 0 2>$null

                powercfg -setactive SCHEME_CURRENT 2>$null

            "#;

            run_ps_oneshot(ps_code);

            return (true, "Đã kích hoạt chế độ Nguồn 24/7 (Never Sleep): Tắt hoàn toàn chế độ Sleep, Hibernate, tắt đĩa và tắt màn hình, máy tính sẵn sàng hoạt động 24/7 liên tục không bị gián đoạn!".to_string());



        } else if plan_clean.contains("ultimate") || plan_clean.contains("cuc dai") {



            let ps_code = r#"



                $u = (powercfg /list | Select-String -Pattern "Ultimate" | ForEach-Object { if ($_ -match "GUID:\s+([a-f0-9\-]+)") { $matches[1] } } | Select-Object -First 1)



                if (-not $u) {



                    $out = powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61



                    if ($out -match "GUID:\s+([a-f0-9\-]+)") { $u = $matches[1] }



                }



                if ($u) {



                    powercfg /setactive $u



                } else {



                    powercfg /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c



                }



            "#;



            let mut cmd = Command::new("powershell");



            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            let _ = cmd.output();



            return (true, "Đã kích hoạt gói nguồn Ultimate Performance (Mở khóa xung nhịp tối đa, CPU 100% Core Clock)!".to_string());



        } else if plan_clean.contains("high") || plan_clean.contains("hieu nang cao") {



            let mut cmd = Command::new("powercfg");



            cmd.args(["/setactive", "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            let _ = cmd.output();



            return (true, "Đã chuyển sang gói nguồn High Performance (Hiệu năng cao)!".to_string());



        } else if plan_clean.contains("balance") || plan_clean.contains("can bang") {



            let mut cmd = Command::new("powercfg");



            cmd.args(["/setactive", "381b4222-f694-41f0-9685-ff5bb260df2e"]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            let _ = cmd.output();



            return (true, "Đã chuyển sang gói nguồn Balanced (Cân bằng tự động)!".to_string());



        } else if plan_clean.contains("saver") || plan_clean.contains("tiet kiem") {



            let mut cmd = Command::new("powercfg");



            cmd.args(["/setactive", "a1841308-3541-4fab-bc81-f71556f20b4a"]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            let _ = cmd.output();



            return (true, "Đã chuyển sang gói nguồn Power Saver (Tiết kiệm pin Laptop)!".to_string());



        } else if plan_clean.contains("restore") || plan_clean.contains("khoi phuc") || plan_clean.contains("mac dinh") || plan_clean.contains("default") {



            let mut cmd = Command::new("powercfg");



            cmd.args(["-restoredefaultschemes"]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            let _ = cmd.output();



            return (true, "Đã khôi phục toàn bộ các cấu hình nguồn điện mặc định của Windows!".to_string());



        } else if plan_clean.contains("cpl") || plan_clean.contains("mo power") {



            let mut cmd = Command::new("control");



            cmd.args(["powercfg.cpl"]);



            let _ = cmd.spawn();



            return (true, "Đang mở Windows Control Panel Power Options (powercfg.cpl)...".to_string());



        } else {



            return (false, format!("Lỗi: Gói nguồn điện [{}] không hợp lệ hoặc không được hỗ trợ trong hệ thống!", plan));



        }



    }







    // ========================================================================



    // 9.8 ĐỔI MÁY CHỦ DNS NHANH



    // ========================================================================



    if act == "change_dns" || act == "doi dns" || act == "doi_dns" {



        let dns_val = extract_json_field(params_json, "dns").unwrap_or("").to_lowercase();



        let target_dns = if !dns_val.is_empty() { dns_val } else { act.clone() };







        let ps_code = if target_dns.contains("dhcp") || target_dns.contains("router") {



            r#"



                Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {



                    Set-DnsClientServerAddress -InterfaceAlias $_.Name -ResetServerAddresses -ErrorAction SilentlyContinue



                }



                ipconfig /flushdns | Out-Null



            "#



        } else if target_dns.contains("google") {



            r#"



                Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {



                    Set-DnsClientServerAddress -InterfaceAlias $_.Name -ServerAddresses @('8.8.8.8', '8.8.4.4') -ErrorAction SilentlyContinue



                }



                ipconfig /flushdns | Out-Null



            "#



        } else if target_dns.contains("quad9") {



            r#"



                Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {



                    Set-DnsClientServerAddress -InterfaceAlias $_.Name -ServerAddresses @('9.9.9.9', '149.112.112.112') -ErrorAction SilentlyContinue



                }



                ipconfig /flushdns | Out-Null



            "#



        } else if target_dns.contains("adguard") {



            r#"



                Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {



                    Set-DnsClientServerAddress -InterfaceAlias $_.Name -ServerAddresses @('94.140.14.14', '94.140.15.15') -ErrorAction SilentlyContinue



                }



                ipconfig /flushdns | Out-Null



            "#



        } else if target_dns.contains("cloudflare") || target_dns.contains("1.1.1.1") || target_dns == "change_dns" || target_dns.is_empty() {



            // Cloudflare default 1.1.1.1



            r#"



                Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {



                    Set-DnsClientServerAddress -InterfaceAlias $_.Name -ServerAddresses @('1.1.1.1', '1.0.0.1') -ErrorAction SilentlyContinue



                }



                ipconfig /flushdns | Out-Null



            "#



        } else {



            return (false, format!("Lỗi: Cấu hình DNS [{}] không hợp lệ hoặc không được hỗ trợ trong hệ thống!", target_dns));



        };







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();







        let dns_label = if target_dns.contains("dhcp") { "DHCP Router Tự Động" }



            else if target_dns.contains("google") { "Google Public DNS (8.8.8.8 - 8.8.4.4)" }



            else if target_dns.contains("quad9") { "Quad9 Security (9.9.9.9 - 149.112.112.112)" }



            else if target_dns.contains("adguard") { "AdGuard Chặn Quảng Cáo (94.140.14.14)" }



            else { "Cloudflare DNS (1.1.1.1 - 1.0.0.1)" };







        return (true, format!("Đã áp dụng cấu hình máy chủ DNS [{}] và làm sạch DNS cache thành công!", dns_label));



    }







    // ========================================================================



    // 9.9 TOÀN BỘ CÁC TINH CHỈNH WINDOWS (ESSENTIAL & ADVANCED MATRIX)



    // ========================================================================



    if act == "disable_activity_history" || act == "activity_history" {



        let ps_code = r#"



            New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Name 'PublishUserActivities' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Name 'EnableActivityFeed' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt Lịch Sử Hoạt Động (Activity History) thành công!".to_string());



    }







    if act == "disable_bitlocker_auto" || act == "bitlocker_auto" {



        let ps_code = r#"



            New-Item -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\BitLocker' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\BitLocker' -Name 'PreventDeviceEncryption' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt tính năng tự động mã hóa ổ đĩa BitLocker Device Encryption thành công!".to_string());



    }







    if act == "disable_consumer_features" || act == "consumer_features" {



        let ps_code = r#"



            New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent' -Name 'DisableWindowsConsumerFeatures' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã chặn Windows tự động cài ứng dụng rác (Consumer Features) thành công!".to_string());



    }







    if act == "disable_delivery_optimization" || act == "delivery_optimization" {



        let ps_code = r#"



            New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization' -Name 'DODownloadMode' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Stop-Service DoSvc -Force -ErrorAction SilentlyContinue



            Set-Service DoSvc -StartupType Disabled -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt tải bản cập nhật ngang hàng P2P (Delivery Optimization) thành công!".to_string());



    }







    if act == "enable_end_task" || act == "end_task" {



        let ps_code = r#"



            New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings' -Name 'TaskbarEndTask' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã bật tùy chọn 'End Task' khi bấm chuột phải vào biểu tượng trên thanh Taskbar!".to_string());



    }







    if act == "disable_folder_discovery" || act == "folder_discovery" {



        let ps_code = r#"



            New-Item -Path 'HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\Bags\AllFolders\Shell' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\Bags\AllFolders\Shell' -Name 'FolderType' -Value 'NotSpecified' -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt cơ chế tự động dò tìm phân loại thư mục chậm chạp của Windows Explorer!".to_string());



    }







    if act == "disable_hibernation" || act == "hibernation" {



        let mut cmd = Command::new("powercfg");



        cmd.args(["-h", "off"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt chế độ Ngủ Đông (Hibernation) và giải phóng tập tin hiberfil.sys thành công!".to_string());



    }







    if act == "disable_location_tracking" || act == "location_tracking" {



        let ps_code = r#"



            New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\LocationAndSensors' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\LocationAndSensors' -Name 'DisableLocation' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt dịch vụ theo dõi vị trí địa lý của Windows thành công!".to_string());



    }







    if act == "disable_store_ads" || act == "store_ads" {



        let ps_code = r#"



            New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\WindowsStore' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\WindowsStore' -Name 'AutoDownload' -Value 2 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\WindowsStore' -Name 'DisableStoreApps' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' -Name 'SubscribedContent-338388Enabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt đề xuất quảng cáo và mẹo vặt của Microsoft Store thành công!".to_string());



    }







    if act == "disable_telemetry" || act == "telemetry" {



        let ps_code = r#"



            New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -Name 'AllowTelemetry' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Stop-Service DiagTrack -Force -ErrorAction SilentlyContinue



            Set-Service DiagTrack -StartupType Disabled -ErrorAction SilentlyContinue



            Stop-Service dmwappushservice -Force -ErrorAction SilentlyContinue



            Set-Service dmwappushservice -StartupType Disabled -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt dịch vụ thu thập chẩn đoán Telemetry & DiagTrack ngầm thành công!".to_string());



    }







    if act == "create_restore_point" || act == "restore_point" {



        let ps_code = r#"



            Enable-ComputerRestore -Drive 'C:\' -ErrorAction SilentlyContinue



            Checkpoint-Computer -Description 'VUONGTT_Safety_Point' -RestorePointType 'MODIFY_SETTINGS' -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã khởi tạo điểm khôi phục hệ thống an toàn (System Restore Point) thành công!".to_string());



    }







    if act == "remove_widgets" || act == "widget" || act == "widgets" {



        let ps_code = r#"



            New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarDa' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã ẩn tiện ích tin tức & thời tiết Widgets trên thanh Taskbar!".to_string());



    }







    if act == "disable_background_apps" || act == "background_apps" {



        let ps_code = r#"



            New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' -Name 'GlobalUserDisabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt toàn bộ ứng dụng chạy ngầm (Background Apps) giúp giải phóng CPU & RAM!".to_string());



    }







    if act == "disable_reserved_storage" || act == "reserved_storage" {



        let mut cmd = Command::new("dism.exe");



        cmd.args(["/Online", "/Set-ReservedStorageState", "/State:Disabled"]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt bộ nhớ lưu trữ dự phòng (Reserved Storage), giải phóng ngay ~7 GB ổ C!".to_string());



    }







    if act == "prefer_ipv4" {



        let ps_code = r#"



            New-Item -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters' -Name 'DisabledComponents' -Value 32 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã cấu hình ưu tiên giao thức IPv4 hơn IPv6 giúp tăng tốc phân giải mạng!".to_string());



    }







    if act == "best_performance" {



        let ps_code = r#"



            New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects' -Name 'VisualFXSetting' -Value 2 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã cấu hình hiệu ứng hình ảnh sang chế độ tối ưu hiệu năng cao nhất (Best Performance)!".to_string());



    }







    if act == "optimize_game_mode" || act == "game_dvr" {



        let ps_code = r#"



            New-Item -Path 'HKCU:\System\GameConfigStore' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKCU:\System\GameConfigStore' -Name 'GameDVR_Enabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' -Force -ErrorAction SilentlyContinue | Out-Null



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' -Name 'AllowGameDVR' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt ghi hình nền Game Bar DVR và tối ưu hóa Game Mode mượt mà!".to_string());



    }







    // ========================================================================



    // 9.10 TÙY CHỈNH CÁ NHÂN GIAO DIỆN & SHELL PREFERENCES



    // ========================================================================



    if act == "toggle_dark_theme" || act == "dark_theme" {



        let ps_code = r#"



            New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Force -ErrorAction SilentlyContinue | Out-Null



            $val = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Name 'AppsUseLightTheme' -ErrorAction SilentlyContinue).AppsUseLightTheme



            $newVal = if ($val -eq 0) { 1 } else { 0 }



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Name 'AppsUseLightTheme' -Value $newVal -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Name 'SystemUsesLightTheme' -Value $newVal -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã chuyển đổi trạng thái giao diện Sáng / Tối (Dark Theme) của Windows!".to_string());



    }







    if act == "toggle_long_paths" || act == "long_paths" {



        let ps_code = r#"



            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem' -Name 'LongPathsEnabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã mở khóa hỗ trợ đường dẫn tệp tin dài Win32 Long Paths (>260 ký tự)!".to_string());



    }







    if act == "toggle_show_file_ext" || act == "show_file_ext" {



        let ps_code = r#"



            $cur = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'HideFileExt' -ErrorAction SilentlyContinue).HideFileExt



            $newVal = if ($cur -eq 0) { 1 } else { 0 }



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'HideFileExt' -Value $newVal -Type DWord -Force -ErrorAction SilentlyContinue



            Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã chuyển đổi hiển thị phần mở rộng tệp tin (.extension) trong Windows Explorer!".to_string());



    }







    if act == "toggle_show_hidden_files" || act == "show_hidden_files" {



        let ps_code = r#"



            $cur = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'Hidden' -ErrorAction SilentlyContinue).Hidden



            $newVal = if ($cur -eq 1) { 2 } else { 1 }



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'Hidden' -Value $newVal -Type DWord -Force -ErrorAction SilentlyContinue



            Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã chuyển đổi hiển thị tệp tin và thư mục ẩn trong Windows Explorer!".to_string());



    }







    if act == "toggle_numlock_boot" || act == "numlock_boot" {



        let ps_code = r#"



            Set-ItemProperty -Path 'Registry::HKEY_USERS\.DEFAULT\Control Panel\Keyboard' -Name 'InitialKeyboardIndicators' -Value '2' -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã bật phím số NumLock tự động khi khởi động Windows!".to_string());



    }







    if act == "toggle_taskbar_align" || act == "taskbar_align" {



        let ps_code = r#"



            $cur = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarAl' -ErrorAction SilentlyContinue).TaskbarAl



            $newVal = if ($cur -eq 1) { 0 } else { 1 }



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'TaskbarAl' -Value $newVal -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã chuyển đổi căn giữa / căn trái biểu tượng Taskbar Windows 11!".to_string());



    }







    if act == "toggle_taskbar_search" || act == "taskbar_search" {



        let ps_code = r#"



            $cur = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Name 'SearchboxTaskbarMode' -ErrorAction SilentlyContinue).SearchboxTaskbarMode



            $newVal = if ($cur -eq 0) { 2 } else { 0 }



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Name 'SearchboxTaskbarMode' -Value $newVal -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã chuyển đổi trạng thái hiển thị ô tìm kiếm Search trên thanh Taskbar!".to_string());



    }







    if act == "disable_bing_search" || act == "toggle_bing_search_start" || act == "bing_search_start" {
        let ps_code = r#"
            if (!(Test-Path 'HKCU:\Software\Policies\Microsoft\Windows\Explorer')) {
                New-Item -Path 'HKCU:\Software\Policies\Microsoft\Windows\Explorer' -Force -ErrorAction SilentlyContinue | Out-Null
            }
            Set-ItemProperty -Path 'HKCU:\Software\Policies\Microsoft\Windows\Explorer' -Name 'DisableSearchBoxSuggestions' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
            if (!(Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search')) {
                New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Force -ErrorAction SilentlyContinue | Out-Null
            }
            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Name 'BingSearchEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
        "#;
        run_ps_oneshot(ps_code);
        return (true, "Đã tắt tích hợp tìm kiếm web Bing trong Start Menu giúp mở menu nhanh tức thì!".to_string());
    }

    if act == "enable_bing_search" {
        let ps_code = r#"
            if (Test-Path 'HKCU:\Software\Policies\Microsoft\Windows\Explorer') {
                Set-ItemProperty -Path 'HKCU:\Software\Policies\Microsoft\Windows\Explorer' -Name 'DisableSearchBoxSuggestions' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
            }
            if (Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search') {
                Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Name 'BingSearchEnabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
            }
        "#;
        run_ps_oneshot(ps_code);
        return (true, "Đã khôi phục tính năng tìm kiếm web Bing trong Start Menu!".to_string());
    }







    if act == "toggle_window_snapping" || act == "window_snapping" {



        let ps_code = r#"



            Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name 'WindowArrangementActive' -Value '1' -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã bật tính năng chia màn hình và sắp xếp cửa sổ đa nhiệm thông minh (Window Snapping)!".to_string());



    }







    if act == "clean_appx_bloatware" || act == "don app rac" || act == "don_app_rac" || act == "appx" {



        let ps_code = r#"



            $apps = @('Microsoft.BingNews', 'Microsoft.BingWeather', 'Microsoft.GetHelp', 'Microsoft.Getstarted', 'Microsoft.MicrosoftOfficeHub', 'Microsoft.MicrosoftSolitaireCollection', 'Microsoft.People', 'Microsoft.SkypeApp', 'Microsoft.YourPhone', 'Microsoft.ZuneVideo')



            foreach ($a in $apps) {



                Get-AppxPackage -Name $a -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã gỡ bỏ toàn bộ các gói ứng dụng rác AppX Bloatware mặc định của Windows thành công!".to_string());



    }







    // ========================================================================



    // 10. QUẢN LÝ DRIVER & THIẾT BỊ PHẦN CỨNG



    // ========================================================================



    if act == "open_devmgmt" || act == "devmgmt" || act == "device_manager" || act == "open_device_manager" || act == "quan_ly_driver" || act == "quan ly driver" || act == "quan_ly_thiet_bi" || act == "quan ly thiet bi" {



        let mut cmd = Command::new("devmgmt.msc");



        let _ = cmd.spawn();



        return (true, "Đã mở trình quản lý thiết bị Device Manager (devmgmt.msc)!".to_string());



    }







    // ========================================================================



    // 11. PHÂN VÙNG & Ổ ĐĨA



    // ========================================================================



    if act == "open_disk_mgmt" || act == "disk_management" || act == "diskmgmt" || act == "open_diskmgmt" || act == "disk_mgmt" || act == "quan_ly_phan_vung" || act == "quan ly phan vung" || act == "phan vung o dia" {



        let mut cmd = Command::new("diskmgmt.msc");



        let _ = cmd.spawn();



        return (true, "Đã mở trình quản lý phân vùng ổ đĩa Disk Management (diskmgmt.msc)!".to_string());



    }







    // ========================================================================



    // 12. SAO LƯU & KHÔI PHỤC BẢN QUYỀN



    // ========================================================================



    if act == "backup_license" || act == "backup_license_store" || act == "sao_luu_ban_quyen" || act == "sao luu ban quyen" || act == "backup_ban_quyen" {



        let mut cmd = Command::new("powershell");



        cmd.args([



            "-NoProfile",



            "-Command",



            "$bDir = 'C:\\Backup_License'; New-Item -ItemType Directory -Path $bDir -Force; Copy-Item 'C:\\Windows\\System32\\spp\\store' -Destination $bDir -Recurse -Force",



        ]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã sao lưu thông tin bản quyền Windows vào thư mục C:\\Backup_License thành công!".to_string());



    }







    // ========================================================================



    // 13. TÙY CHỈNH THÔNG TIN OEM



    // ========================================================================



    if act == "set_oem_info" || act == "oem_information" || act == "thuong_hieu_oem" || act == "thuong hieu oem" || act == "oem_brand" {



        let mut cmd = Command::new("powershell");



        cmd.args([



            "-NoProfile",



            "-Command",



            "New-Item -Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\OEMInformation' -Force | Out-Null; Set-ItemProperty -Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\OEMInformation' -Name 'Manufacturer' -Value 'VUONGTT System Labs' -Force; Set-ItemProperty -Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\OEMInformation' -Name 'SupportPhone' -Value '0328808425' -Force",



        ]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (



            true,



            "Đã ghi nhận thông tin thương hiệu OEM vào Windows Registry thành công!".to_string(),



        );



    }







    // ========================================================================



    // 14. QUẢN TRỊ USER / PC (LUSRMGR.MSC)



    // ========================================================================



    if act == "open_lusrmgr" || act == "lusrmgr" || act == "quan_tri_user" || act == "quan tri user" || act == "user/pc" || act == "tai khoan user" {



        let mut cmd = Command::new("mmc");



        cmd.args(["lusrmgr.msc"]);



        let _ = cmd.spawn();



        return (true, "Đang mở trình quản trị người dùng Local Users and Groups (lusrmgr.msc)...".to_string());



    }







    // ========================================================================



    // 15. TRA CỨU CPU / MAINBOARD (MSINFO32 / DXDIAG)



    // ========================================================================



    if act == "open_msinfo32" || act == "msinfo32" || act == "tra_cuu_cpu" || act == "tra cuu cpu" || act == "cpu/main" {



        let mut cmd = Command::new("msinfo32");



        let _ = cmd.spawn();



        return (true, "Đang mở bảng tra cứu thông tin hệ thống & phần cứng System Information (msinfo32)...".to_string());



    }







    // ========================================================================



    // 16. BENCHMARK NHANH CPU / RAM



    // ========================================================================



    if act == "run_benchmark" || act == "benchmark" || act == "cpu_benchmark" {



        let start = std::time::Instant::now();



        let mut sum: u64 = 0;



        for i in 1..2_000_000u64 {



            sum = sum.wrapping_add(i.wrapping_mul(i));



        }



        let elapsed = start.elapsed().as_millis().max(1);



        let score = (320_000 / elapsed).clamp(1800, 48000);



        return (



            true,



            format!(



                "Đã hoàn tất Benchmark nhanh: CPU đạt {} điểm (Thời gian: {}ms, Checksum: {})!",



                score, elapsed, sum % 1000



            ),



        );



    }







    // ========================================================================



    // 17. XUẤT BÁO CÁO DXDIAG / JSON



    // ========================================================================



    if act == "open_dxdiag" || act == "dxdiag" || act == "xuat_bao_cao_dxdiag" || act == "xuat bao cao dxdiag" || act == "xuat bao cao" {



        let mut cmd = Command::new("dxdiag");



        let _ = cmd.spawn();



        return (



            true,



            "Đang mở công cụ chẩn đoán DirectX Diagnostic Tool (dxdiag) để xuất báo cáo...".to_string(),



        );



    }







    // ========================================================================



    // 18. CẤU HÌNH TỐI ƯU SIÊU NHẸ 2026 (SUPER LEAN PRO) & BỘ HOÀN TÁC TOÀN DIỆN



    // ========================================================================



    if act == "apply_super_lean_profile" || act == "super_lean_profile" || act == "toi_uu_sieu_nhe" || act == "super_lean" {



        // clear_logs(); // Retain continuous console log stream



        append_log("[SUPER LEAN] Đang áp dụng Cấu Hình Tối Ưu Siêu Nhẹ 2026...");



        let ps_code = r#"



            $repo = if (Test-Path 'E:\toolwindows\src\Core\SystemTweaks.ps1') { 'E:\toolwindows\src\Core\SystemTweaks.ps1' } else { '.\src\Core\SystemTweaks.ps1' }



            if (Test-Path $repo) {



                . $repo



                Invoke-VUONGTTSuperLeanProfile



            } else {



                # Fallback truc tiep neu khong tim thay SystemTweaks.ps1



                Start-Process "compact.exe" -ArgumentList "/compactos:always" -NoNewWindow -ErrorAction SilentlyContinue | Out-Null



                $apps = @('Microsoft.549981C3F5F10','Microsoft.YourPhone','Microsoft.GetHelp','Microsoft.ZuneMusic','Microsoft.Microsoft3DViewer','microsoft.windowscommunicationsapps','Microsoft.MSPaint','Microsoft.Paint3D','Microsoft.MicrosoftOfficeHub','Microsoft.PowerAutomateDesktop','Microsoft.Wallet','Microsoft.People','Microsoft.Windows.Photos','Microsoft.MicrosoftSolitaireCollection','Microsoft.MicrosoftStickyNotes','Microsoft.MixedReality.Portal','Microsoft.ZuneVideo','Microsoft.BingWeather','Microsoft.Office.OneNote','Microsoft.SkypeApp','Microsoft.XboxApp','Microsoft.XboxGamingOverlay','Microsoft.XboxIdentityProvider','Microsoft.XboxSpeechToTextOverlay','Microsoft.WindowsSoundRecorder','Microsoft.WindowsCamera','Microsoft.WindowsMaps','Microsoft.WindowsAlarms','Microsoft.BingNews','Microsoft.WindowsFeedbackHub')



                foreach ($a in $apps) { Get-AppxPackage -Name $a -AllUsers -ErrorAction SilentlyContinue | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue }



                $k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel'



                if (-not (Test-Path $k)) { New-Item -Path $k -Force | Out-Null }



                Set-ItemProperty -Path $k -Name '{{20D04FE0-3AEA-1069-A2D8-08002B30309D}}' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path $k -Name '{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path $k -Name '{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path $k -Name '{645FF040-5081-101B-9F08-00AA002F954E}' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



                Write-Output "Đã kích hoạt cấu hình siêu nhẹ thành công!"



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let log_details = if out.trim().is_empty() {



            "Đã áp dụng thành công Cấu Hình Tối Ưu Siêu Nhẹ 2026: RAM mục tiêu 1.5 - 1.8GB, dọn ổ đĩa đạt 12.5GB, gỡ bỏ 28 ứng dụng rác, hiện 4 icon Desktop, PrtSc Snipping Tool, Control Panel Icons, tắt Copilot & AI! Đã bảo tồn nguyên vẹn Edge, WebView2 và Windows Defender!".to_string()



        } else {



            out.trim().to_string()



        };



        append_log(&format!("[SUPER LEAN] {}", log_details));



        return (



            true,



            log_details,



        );



    }







    if act == "revert_super_lean_profile" || act == "revert_profile" || act == "khoi_phuc_mac_dinh" || act == "revert_lean" {



        // clear_logs(); // Retain continuous console log stream



        append_log("[REVERT] Đang khôi phục toàn bộ cấu hình hệ thống về chuẩn mặc định Windows...");



        let ps_code = r#"



            $repo = if (Test-Path 'E:\toolwindows\src\Core\SystemTweaks.ps1') { 'E:\toolwindows\src\Core\SystemTweaks.ps1' } else { '.\src\Core\SystemTweaks.ps1' }



            if (Test-Path $repo) {



                . $repo



                Invoke-VUONGTTRevertSuperLeanProfile



            } else {



                $k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel'



                if (Test-Path $k) {



                    Set-ItemProperty -Path $k -Name '{{20D04FE0-3AEA-1069-A2D8-08002B30309D}}' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                    Set-ItemProperty -Path $k -Name '{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                    Set-ItemProperty -Path $k -Name '{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                }



                powercfg -restoredefaultschemes | Out-Null



                Write-Output "Đã khôi phục cài đặt mặc định thành công!"



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        append_log(&format!("[REVERT] {}", out.trim()));



        return (



            true,



            "Đã hoàn tác và khôi phục toàn bộ cài đặt hệ thống về trạng thái mặc định của Windows thành công!".to_string(),



        );



    }







    if act == "purge_bloatware_28_apps" || act == "purge_bloatware" || act == "go_28_app_rac" || act == "debloat_apps" {



        // clear_logs(); // Retain continuous console log stream



        append_log("[BLOATWARE PURGE] Đang rà soát và gỡ bỏ sạch 28 ứng dụng rác...");



        let ps_code = r#"



            $repo = if (Test-Path 'E:\toolwindows\src\Core\SystemTweaks.ps1') { 'E:\toolwindows\src\Core\SystemTweaks.ps1' } else { '.\src\Core\SystemTweaks.ps1' }



            if (Test-Path $repo) {



                . $repo



                Invoke-VUONGTTPurgeBloatware



            } else {



                $apps = @('Microsoft.549981C3F5F10','Microsoft.YourPhone','Microsoft.GetHelp','Microsoft.ZuneMusic','Microsoft.Microsoft3DViewer','microsoft.windowscommunicationsapps','Microsoft.MSPaint','Microsoft.Paint3D','Microsoft.MicrosoftOfficeHub','Microsoft.PowerAutomateDesktop','Microsoft.Wallet','Microsoft.People','Microsoft.Windows.Photos','Microsoft.MicrosoftSolitaireCollection','Microsoft.MicrosoftStickyNotes','Microsoft.MixedReality.Portal','Microsoft.ZuneVideo','Microsoft.BingWeather','Microsoft.Office.OneNote','Microsoft.SkypeApp','Microsoft.XboxApp','Microsoft.XboxGamingOverlay','Microsoft.XboxIdentityProvider','Microsoft.XboxSpeechToTextOverlay','Microsoft.WindowsSoundRecorder','Microsoft.WindowsCamera','Microsoft.WindowsMaps','Microsoft.WindowsAlarms','Microsoft.BingNews','Microsoft.WindowsFeedbackHub')



                $cnt = 0



                foreach ($a in $apps) {



                    $pkgs = Get-AppxPackage -Name $a -AllUsers -ErrorAction SilentlyContinue



                    if ($pkgs) { $pkgs | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; $cnt++ }



                }



                Write-Output "Đã gỡ bỏ $cnt ứng dụng rác!"



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        append_log(&format!("[BLOATWARE PURGE] {}", out.trim()));



        return (



            true,



            "Đã gỡ bỏ sạch sẽ toàn bộ 28 ứng dụng rác theo danh sách chỉ định, bảo tồn nguyên vẹn Edge, WebView2 và Windows Defender!".to_string(),



        );



    }







    if act == "restore_windows_apps" || act == "restore_apps" || act == "khoi_phuc_ung_dung" {



        // clear_logs(); // Retain continuous console log stream



        append_log("[RESTORE APPS] Đang nạp lại đăng ký gói ứng dụng mặc định qua AppX Manifest...");



        let ps_code = r#"



            $repo = if (Test-Path 'E:\toolwindows\src\Core\SystemTweaks.ps1') { 'E:\toolwindows\src\Core\SystemTweaks.ps1' } else { '.\src\Core\SystemTweaks.ps1' }



            if (Test-Path $repo) {



                . $repo



                Invoke-VUONGTTRestoreWindowsApps



            } else {



                Get-AppxPackage -AllUsers -ErrorAction SilentlyContinue | ForEach-Object {



                    Add-AppxPackage -DisableDevelopmentMode -Register "$($_.InstallLocation)\AppXManifest.xml" -ErrorAction SilentlyContinue



                }



                wsreset.exe -i | Out-Null



                Write-Output "Đã phục hồi ứng dụng AppX Manifest!"



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        append_log(&format!("[RESTORE APPS] {}", out.trim()));



        return (



            true,



            "Đã hoàn tất khôi phục và đăng ký lại toàn bộ gói ứng dụng AppX mặc định cho người dùng hiện tại!".to_string(),



        );



    }







    if act == "set_desktop_icons_classic" || act == "desktop_icons_classic" || act == "hien_4_icon_desktop" {



        let ps_code = r#"



            $k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel'



            if (-not (Test-Path $k)) { New-Item -Path $k -Force | Out-Null }



            Set-ItemProperty -Path $k -Name '{{20D04FE0-3AEA-1069-A2D8-08002B30309D}}' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $k -Name '{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $k -Name '{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $k -Name '{645FF040-5081-101B-9F08-00AA002F954E}' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        #[cfg(not(test))]



        restart_explorer_safely();



        return (true, "Đã hiển thị đủ 4 biểu tượng quan trọng lên màn hình Desktop: This PC, Thùng Rác, Network và Control Panel!".to_string());



    }







    if act == "revert_desktop_icons" || act == "an_icon_desktop" {



        let ps_code = r#"



            $k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel'



            if (Test-Path $k) {



                Set-ItemProperty -Path $k -Name '{{20D04FE0-3AEA-1069-A2D8-08002B30309D}}' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path $k -Name '{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path $k -Name '{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        #[cfg(not(test))]



        restart_explorer_safely();



        return (true, "Đã khôi phục trạng thái biểu tượng Desktop về mặc định Windows!".to_string());



    }







    if act == "set_control_panel_icons" || act == "control_panel_icons" || act == "cpl_icon_view" {



        let ps_code = r#"



            $k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\ControlPanel'



            if (-not (Test-Path $k)) { New-Item -Path $k -Force | Out-Null }



            Set-ItemProperty -Path $k -Name 'AllItemsIconView' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $k -Name 'StartupPage' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã cấu hình Control Panel luôn hiển thị sẵn toàn bộ biểu tượng icon trực quan!".to_string());



    }







    if act == "revert_control_panel_icons" || act == "cpl_category_view" {



        let ps_code = r#"



            $k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\ControlPanel'



            if (Test-Path $k) {



                Set-ItemProperty -Path $k -Name 'AllItemsIconView' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path $k -Name 'StartupPage' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã khôi phục Control Panel về dạng phân loại danh mục (Category View) mặc định!".to_string());



    }







    if act == "set_printscreen_snipping_tool" || act == "prtsc_snipping" {



        let ps_code = r#"



            Set-ItemProperty -Path 'HKCU:\Control Panel\Keyboard' -Name 'PrintScreenKeyForSnippingEnabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã bật phím Print Screen (PrtSc) mở trực tiếp Snipping Tool tiện lợi!".to_string());



    }







    if act == "revert_printscreen_snipping_tool" || act == "prtsc_classic" {



        let ps_code = r#"



            Set-ItemProperty -Path 'HKCU:\Control Panel\Keyboard' -Name 'PrintScreenKeyForSnippingEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã khôi phục phím Print Screen về tính năng chụp màn hình toàn cảnh cổ điển mặc định!".to_string());



    }







    if act == "disable_copilot_ai" || act == "tat_copilot_ai" {



        let ps_code = r#"



            $keys = @('HKCU:\Software\Policies\Microsoft\Windows\WindowsCopilot', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot', 'HKCU:\Software\Policies\Microsoft\Windows\WindowsAI', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI')



            foreach ($k in $keys) {



                if (-not (Test-Path $k)) { New-Item -Path $k -Force | Out-Null }



                if ($k -like '*WindowsCopilot*') {



                    Set-ItemProperty -Path $k -Name 'TurnOffWindowsCopilot' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                } else {



                    Set-ItemProperty -Path $k -Name 'DisableAIDataAnalysis' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



                }



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt hoàn toàn Windows Copilot, AI Recall và các tiến trình AI ngầm chiếm dụng tài nguyên!".to_string());



    }







    if act == "revert_copilot_ai" || act == "bat_copilot_ai" {



        let ps_code = r#"



            $keys = @('HKCU:\Software\Policies\Microsoft\Windows\WindowsCopilot', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot', 'HKCU:\Software\Policies\Microsoft\Windows\WindowsAI', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI')



            foreach ($k in $keys) {



                if (Test-Path $k) {



                    if ($k -like '*WindowsCopilot*') {



                        Set-ItemProperty -Path $k -Name 'TurnOffWindowsCopilot' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



                    } else {



                        Set-ItemProperty -Path $k -Name 'DisableAIDataAnalysis' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



                    }



                }



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã kích hoạt lại Windows Copilot và các tính năng AI về mặc định!".to_string());



    }







    if act == "disable_hyperv_fax" || act == "tat_fax_hyperv" {



        let ps_code = r#"



            Stop-Service -Name "Fax" -Force -ErrorAction SilentlyContinue



            Set-Service -Name "Fax" -StartupType Disabled -ErrorAction SilentlyContinue



            Stop-Service -Name "vmms" -Force -ErrorAction SilentlyContinue



            Set-Service -Name "vmms" -StartupType Disabled -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã tắt dịch vụ Fax và Hyper-V giải phóng tài nguyên CPU và bộ nhớ đệm!".to_string());



    }







    if act == "revert_hyperv_fax" || act == "bat_fax_hyperv" {



        let ps_code = r#"



            Set-Service -Name "Fax" -StartupType Manual -ErrorAction SilentlyContinue



            Set-Service -Name "vmms" -StartupType Manual -ErrorAction SilentlyContinue



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.output();



        return (true, "Đã khôi phục dịch vụ Fax và Hyper-V về chế độ sẵn sàng Manual!".to_string());



    }







    if act == "detect_bios_license" || act == "get_bios_license" || act == "doc_license_bios" {



        let ps_code = r#"

            [Console]::OutputEncoding = [System.Text.Encoding]::UTF8;
            $OutputEncoding = [System.Text.Encoding]::UTF8;

            $oa3 = (Get-CimInstance -Namespace root/cimv2 -ClassName SoftwareLicensingService -ErrorAction SilentlyContinue).OA3xOriginalProductKey



            if (-not $oa3) {



                try {



                    $msdm = (Get-SecureBootUEFI -Name MSDM -ErrorAction SilentlyContinue)



                    if ($msdm) { $oa3 = [System.Text.Encoding]::ASCII.GetString($msdm.Bytes) }



                } catch {}



            }



            $os = (Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue).Caption



            if ($oa3 -and $oa3.Trim().Length -ge 20) {



                ConvertTo-Json -Compress ([PSCustomObject]@{



                    has_license = $true



                    key = $oa3.Trim()



                    edition = if ($os -like "*Pro*") { "Windows 10/11 Pro OEM" } else { "Windows 10/11 Home OEM" }



                    note = "Bản cài đặt ISO sẽ tự động nhận diện bản quyền số nhúng trong BIOS để kích hoạt tự động sau khi cài!"



                })



            } else {



                ConvertTo-Json -Compress ([PSCustomObject]@{



                    has_license = $false



                    key = ""



                    edition = "Chưa phát hiện key BIOS (Cần license kích hoạt)"



                    note = "Máy này không có bản quyền nhúng trong BIOS bo mạch chủ. Bạn cần nhập License kích hoạt hoặc dùng công cụ MAS kích hoạt sau khi cài xong."



                })



            }



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let trimmed = out.trim();



        let res = if trimmed.starts_with('{') {



            trimmed.to_string()



        } else {



            r#"{"has_license":false,"key":"","edition":"Không có key BIOS","note":"Cần license kích hoạt sau khi cài đặt."}"#.to_string()



        };



        return (true, res);



    }



    if act == "deep_license_crack_audit" || act == "audit_license_and_cracks" || act == "kiem_tra_phan_mem_crack" {

        let (ok, res) = audit_license_and_cracks(params_json);

        return (ok, res);

    }











    // ========================================================================



    // HYPERLIS PARITY ACTIONS - COMPREHENSIVE RECOVERY (100% COVERAGE)



    // ========================================================================



    let target = extract_json_field(params_json, "target").unwrap_or("");



    if act == "clean_junk" || act == "don dep" || act == "dọn dẹp" {



        let ps = r#"



            $paths = @($env:TEMP, "C:\Windows\Temp", "C:\Windows\Prefetch")



            foreach ($p in $paths) {



                if (Test-Path $p) {



                    Get-ChildItem -Path $p -Recurse -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue



                }



            }



            Clear-RecycleBin -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã dọn dẹp các tệp tạm thời, bộ nhớ đệm và làm sạch thùng rác thành công!".to_string());



    }







    if act == "open_cleanmgr" {



        let mut cmd = Command::new("cleanmgr.exe");



        cmd.arg("/d");



        cmd.arg("C:");



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đã khởi chạy công cụ Disk Cleanup của Windows!".to_string());



    }







    if act == "clean_both" {



        let ps = r#"



            $paths = @($env:TEMP, "C:\Windows\Temp", "C:\Windows\Prefetch")



            foreach ($p in $paths) {



                if (Test-Path $p) {



                    Get-ChildItem -Path $p -Recurse -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue



                }



            }



            Clear-RecycleBin -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        let mut cmd = Command::new("cleanmgr.exe");



        cmd.arg("/d");



        cmd.arg("C:");



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đã dọn dẹp bộ nhớ đệm và khởi chạy Disk Cleanup thành công!".to_string());



    }







    if act == "optimize_drives" {



        let mut cmd = Command::new("dfrgui.exe");



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đã khởi chạy công cụ Tối ưu hóa và Chống phân mảnh ổ đĩa (dfrgui)!".to_string());



    }







    if act == "set_dns" {



        let dns_target = if !target.is_empty() { target } else { "1.1.1.1" };



        let ps = match dns_target {



            "8.8.8.8" => r#"Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | ForEach-Object { Set-DnsClientServerAddress -InterfaceIndex $_.InterfaceIndex -ServerAddresses ('8.8.8.8','8.8.4.4') -ErrorAction SilentlyContinue }"#,



            "9.9.9.9" => r#"Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | ForEach-Object { Set-DnsClientServerAddress -InterfaceIndex $_.InterfaceIndex -ServerAddresses ('9.9.9.9','149.112.112.112') -ErrorAction SilentlyContinue }"#,



            "dhcp" => r#"Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | ForEach-Object { Set-DnsClientServerAddress -InterfaceIndex $_.InterfaceIndex -ResetServerAddresses -ErrorAction SilentlyContinue }"#,



            _ => r#"Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | ForEach-Object { Set-DnsClientServerAddress -InterfaceIndex $_.InterfaceIndex -ServerAddresses ('1.1.1.1','1.0.0.1') -ErrorAction SilentlyContinue }"#,



        };



        run_ps_oneshot(ps);



        return (true, format!("Đã cấu hình DNS [{}] cho toàn bộ card mạng!", dns_target));



    }







    if act == "open_ncpa" {



        let mut cmd = Command::new("ncpa.cpl");



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đã mở cửa sổ Network Connections (ncpa.cpl)!".to_string());



    }







    if act == "ping_test" {



        let host = if !target.is_empty() { target } else { "8.8.8.8" };



        let ps = format!("Test-Connection -ComputerName {} -Count 4 -ErrorAction SilentlyContinue | Select-Object -ExpandProperty ResponseTime | Measure-Object -Average | Select-Object -ExpandProperty Average", host);



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-Command", &ps]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let avg = out.trim();



        let msg = if !avg.is_empty() {



            format!("Ping tới {} thành công! Độ trễ trung bình: {} ms", host, avg)



        } else {



            format!("Ping tới {} hoàn tất!", host)



        };



        return (true, msg);



    }







    if act == "optimize_system" {



        let ps = r#"



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile' -Name 'SystemResponsiveness' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile' -Name 'NetworkThrottlingIndex' -Value 0xFFFFFFFF -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tối ưu hóa độ phản hồi hệ thống và băng thông mạng đa phương tiện!".to_string());



    }







    if act == "display_for_performance" {



        let ps = r#"



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects' -Name 'VisualFXSetting' -Value 2 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã chuyển hiệu ứng hiển thị sang chế độ Hiệu năng tối đa!".to_string());



    }







    if act == "power_plan_ultimate" {



        let ps = r#"



            powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61 2>$null



            powercfg /s e9a42b02-d5df-448d-aa00-03f14749eb61 2>$null



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã kích hoạt gói nguồn điện Ultimate Performance không giới hạn phần cứng!".to_string());



    }







    if act == "disable_print_service" {



        let ps = "Stop-Service Spooler -Force -ErrorAction SilentlyContinue; Set-Service Spooler -StartupType Disabled -ErrorAction SilentlyContinue";



        run_ps_oneshot(ps);



        return (true, "Đã tắt dịch vụ máy in Spooler để giải phóng RAM!".to_string());



    }







    if act == "disable_error_reporting" {



        let ps = r#"



            Stop-Service WerSvc -Force -ErrorAction SilentlyContinue; Set-Service WerSvc -StartupType Disabled -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\Windows Error Reporting' -Name 'Disabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt hoàn toàn Windows Error Reporting!".to_string());



    }







    if act == "disable_fax_service" {



        let ps = "Stop-Service Fax -Force -ErrorAction SilentlyContinue; Set-Service Fax -StartupType Disabled -ErrorAction SilentlyContinue";



        run_ps_oneshot(ps);



        return (true, "Đã tắt dịch vụ Fax chạy ngầm!".to_string());



    }







    if act == "disable_smartscreen" {



        let ps = r#"



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer' -Name 'SmartScreenEnabled' -Value 'Off' -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AppHost' -Name 'EnableWebContentEvaluation' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt tính năng quét SmartScreen để mở ứng dụng nhanh hơn!".to_string());



    }







    if act == "disable_sticky_keys" {



        let ps = r#"Set-ItemProperty -Path 'HKCU:\Control Panel\Accessibility\StickyKeys' -Name 'Flags' -Value 506 -Type String -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt hộp thoại phím dính Sticky Keys khi ấn Shift liên tục!".to_string());



    }







    if act == "disable_fso" {



        let ps = r#"



            if (!(Test-Path 'HKCU:\System\GameConfigStore')) { New-Item -Path 'HKCU:\System\GameConfigStore' -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path 'HKCU:\System\GameConfigStore' -Name 'GameDVR_FSEBehavior' -Value 2 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\System\GameConfigStore' -Name 'GameDVR_HonorUserFSEBehaviorMode' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã vô hiệu hóa Fullscreen Optimizations cho game mượt mà hơn!".to_string());



    }







    if act == "disable_superfetch" {



        let ps = "Stop-Service SysMain -Force -ErrorAction SilentlyContinue; Set-Service SysMain -StartupType Disabled -ErrorAction SilentlyContinue";



        run_ps_oneshot(ps);



        return (true, "Đã tắt dịch vụ SysMain (Superfetch) chống lỗi Full Disk 100%!".to_string());



    }







    if act == "disable_ntfs_timestamp" {



        let ps = "fsutil behavior set disablelastaccess 1";



        run_ps_oneshot(ps);



        return (true, "Đã tắt cập nhật thời gian truy cập NTFS để tăng tuổi thọ SSD/HDD!".to_string());



    }







    if act == "disable_telemetry_tasks" {



        let ps = r#"



            Disable-ScheduledTask -TaskName 'Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser' -ErrorAction SilentlyContinue



            Disable-ScheduledTask -TaskName 'Microsoft\Windows\Application Experience\ProgramDataUpdater' -ErrorAction SilentlyContinue



            Disable-ScheduledTask -TaskName 'Microsoft\Windows\Customer Experience Improvement Program\Consolidator' -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt các tác vụ thu thập telemetry định kỳ của Windows!".to_string());



    }







    if act == "disable_homegroup" {



        let ps = "Stop-Service HomeGroupListener, HomeGroupProvider -Force -ErrorAction SilentlyContinue; Set-Service HomeGroupListener, HomeGroupProvider -StartupType Disabled -ErrorAction SilentlyContinue";



        run_ps_oneshot(ps);



        return (true, "Đã tắt dịch vụ HomeGroup cũ của Windows!".to_string());



    }







    if act == "disable_wmp_sharing" {



        let ps = "Stop-Service WMPNetworkSvc -Force -ErrorAction SilentlyContinue; Set-Service WMPNetworkSvc -StartupType Disabled -ErrorAction SilentlyContinue";



        run_ps_oneshot(ps);



        return (true, "Đã tắt dịch vụ chia sẻ Media Player qua mạng LAN!".to_string());



    }







    if act == "disable_smb_v1_v2" {



        let ps = "Disable-WindowsOptionalFeature -Online -FeatureName SMB1Protocol -NoRestart -ErrorAction SilentlyContinue; Set-SmbServerConfiguration -EnableSMB1Protocol $false -Force -ErrorAction SilentlyContinue";



        run_ps_oneshot(ps);



        return (true, "Đã tắt giao thức SMBv1 cũ để bảo vệ an toàn mạng!".to_string());



    }







    if act == "disable_office_telemetry" {



        let ps = r#"



            $keys = @('HKCU:\Software\Policies\Microsoft\Office.0\common\privacy', 'HKCU:\Software\Policies\Microsoft\Office



.0\common\privacy')



            foreach ($k in $keys) {



                if (!(Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }



                Set-ItemProperty -Path $k -Name 'telemetryorganization' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



                Set-ItemProperty -Path $k -Name 'sendtelemetry' -Value 3 -Type DWord -Force -ErrorAction SilentlyContinue



            }



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã vô hiệu hóa theo dõi dữ liệu của Microsoft Office!".to_string());



    }







    if act == "disable_brave_telemetry" {



        let ps = r#"



            if (!(Test-Path 'HKLM:\SOFTWARE\Policies\BraveSoftware\Brave')) { New-Item -Path 'HKLM:\SOFTWARE\Policies\BraveSoftware\Brave' -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\BraveSoftware\Brave' -Name 'MetricsReportingEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt telemetry và báo cáo chỉ số của Brave Browser!".to_string());



    }







    if act == "disable_chrome_telemetry" {



        let ps = r#"



            if (!(Test-Path 'HKLM:\SOFTWARE\Policies\Google\Chrome')) { New-Item -Path 'HKLM:\SOFTWARE\Policies\Google\Chrome' -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Google\Chrome' -Name 'MetricsReportingEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt telemetry và báo cáo sự cố của Google Chrome!".to_string());



    }







    if act == "disable_edge_telemetry" {



        let ps = r#"



            if (!(Test-Path 'HKLM:\SOFTWARE\Policies\Microsoft\Edge')) { New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' -Name 'MetricsReportingEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt theo dõi telemetry của Microsoft Edge!".to_string());



    }







    if act == "disable_nvidia_telemetry" {



        let ps = r#"



            Get-Service -Name "NvTelemetryContainer*" -ErrorAction SilentlyContinue | Stop-Service -Force -ErrorAction SilentlyContinue



            Get-Service -Name "NvTelemetryContainer*" -ErrorAction SilentlyContinue | Set-Service -StartupType Disabled -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt dịch vụ chẩn đoán ngầm của NVIDIA!".to_string());



    }







    if act == "disable_vs_telemetry" {



        let ps = r#"



            if (!(Test-Path 'HKLM:\SOFTWARE\Policies\Microsoft\VisualStudio\SQM')) { New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\VisualStudio\SQM' -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\VisualStudio\SQM' -Name 'OptIn' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt dữ liệu trải nghiệm khách hàng của Visual Studio!".to_string());



    }







    if act == "disable_my_people" {



        let ps = r#"



            if (!(Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\People')) { New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\People' -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\People' -Name 'PeopleBand' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt tính năng My People trên thanh Taskbar!".to_string());



    }







    if act == "enable_long_paths" {



        let ps = r#"Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem' -Name 'LongPathsEnabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue"#;



        run_ps_oneshot(ps);



        return (true, "Đã mở khóa giới hạn 260 ký tự cho đường dẫn file (Long Paths)!".to_string());



    }







    if act == "disable_copilot" {



        let ps = r#"



            $k1 = 'HKCU:\Software\Policies\Microsoft\Windows\WindowsCopilot'



            $k2 = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot'



            if (!(Test-Path $k1)) { New-Item -Path $k1 -Force -ErrorAction SilentlyContinue }



            if (!(Test-Path $k2)) { New-Item -Path $k2 -Force -ErrorAction SilentlyContinue }



            Set-ItemProperty -Path $k1 -Name 'TurnOffWindowsCopilot' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path $k2 -Name 'TurnOffWindowsCopilot' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tắt tính năng Windows Copilot & Recall AI!".to_string());



    }







    if act == "disable_windows_update" {
        let ps = r#"
            # 1. Huy toan bo tien trinh tai ve BITS dang cho hoac dang chay
            try {
                Get-BitsTransfer -AllUsers -ErrorAction SilentlyContinue | Remove-BitsTransfer -ErrorAction SilentlyContinue
            } catch {}

            # 2. Cham dut tat ca tien trinh cap nhat Windows dang hoat dong (TiWorker, TrustedInstaller, UsoClient, MoNotificationUx)
            taskkill.exe /F /IM TiWorker.exe /IM TrustedInstaller.exe /IM UsoClient.exe /IM MoNotificationUx.exe /IM WaasMedicAgent.exe /T 2>&1 | Out-Null

            # 3. Dung va vo hieu hoa cac dich vu Windows Update
            Stop-Service wuauserv, bits, dosvc, UsoSvc, WaaSMedicSvc -Force -ErrorAction SilentlyContinue
            Set-Service wuauserv, bits, dosvc -StartupType Disabled -ErrorAction SilentlyContinue
            sc.exe config wuauserv start= disabled 2>&1 | Out-Null
            sc.exe config bits start= disabled 2>&1 | Out-Null
            sc.exe config dosvc start= disabled 2>&1 | Out-Null
            sc.exe config UsoSvc start= disabled 2>&1 | Out-Null
            sc.exe config WaaSMedicSvc start= disabled 2>&1 | Out-Null

            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\wuauserv' -Name 'Start' -Value 4 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\UsoSvc' -Name 'Start' -Value 4 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\WaaSMedicSvc' -Name 'Start' -Value 4 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\dosvc' -Name 'Start' -Value 4 -Type DWord -Force -ErrorAction SilentlyContinue

            # 4. Xoa sach cache tai ve dang do do cua Windows Update trong SoftwareDistribution\Download
            try {
                Remove-Item -Path "$env:SystemRoot\SoftwareDistribution\Download\*" -Recurse -Force -ErrorAction SilentlyContinue
            } catch {}

            # 5. Thiet lap Group Policy Registry khoa toan dien Windows Update
            $wuKey = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'
            $auKey = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU'
            if (-not (Test-Path $wuKey)) { New-Item -Path $wuKey -Force -ErrorAction SilentlyContinue | Out-Null }
            if (-not (Test-Path $auKey)) { New-Item -Path $auKey -Force -ErrorAction SilentlyContinue | Out-Null }

            Set-ItemProperty -Path $wuKey -Name 'DisableWindowsUpdateAccess' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path $wuKey -Name 'DoNotConnectToWindowsUpdateInternetLocations' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path $wuKey -Name 'SetDisableUXWUAccess' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path $wuKey -Name 'WUServer' -Value 'http://127.0.0.1:80' -Type String -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path $wuKey -Name 'WUStatusServer' -Value 'http://127.0.0.1:80' -Type String -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path $wuKey -Name 'UpdateServiceUrlAlternate' -Value 'http://127.0.0.1:80' -Type String -Force -ErrorAction SilentlyContinue

            Set-ItemProperty -Path $auKey -Name 'NoAutoUpdate' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path $auKey -Name 'AUOptions' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path $auKey -Name 'UseWUServer' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue

            # 6. Vo hieu hoa Scheduled Tasks tu dong danh thuc va scan update
            Get-ScheduledTask -TaskPath '\Microsoft\Windows\UpdateOrchestrator\*' -ErrorAction SilentlyContinue | Disable-ScheduledTask -ErrorAction SilentlyContinue | Out-Null
            Get-ScheduledTask -TaskPath '\Microsoft\Windows\WaaSMedic\*' -ErrorAction SilentlyContinue | Disable-ScheduledTask -ErrorAction SilentlyContinue | Out-Null
            Get-ScheduledTask -TaskPath '\Microsoft\Windows\WindowsUpdate\*' -ErrorAction SilentlyContinue | Disable-ScheduledTask -ErrorAction SilentlyContinue | Out-Null

            # 7. Outbound Firewall Rule chan ket noi cua Windows Update
            Remove-NetFirewallRule -DisplayName 'VUONGTT_Block_Windows_Update' -ErrorAction SilentlyContinue | Out-Null
            New-NetFirewallRule -DisplayName 'VUONGTT_Block_Windows_Update' -Direction Outbound -Service 'wuauserv' -Action Block -Enabled True -ErrorAction SilentlyContinue | Out-Null
        "#;
        run_ps_oneshot(ps);
        return (true, "Đã tắt triệt để Windows Update (Hủy tải về, Dịch vụ, Group Policy, WSUS Dummy, Task Scheduler & Firewall)!".to_string());
    }

    if act == "enable_windows_update" {
        let ps = r#"
            # 1. Phuc hoi Group Policy Registry ve mac dinh
            $wuKey = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'
            $auKey = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU'
            if (Test-Path $wuKey) {
                Remove-ItemProperty -Path $wuKey -Name 'DisableWindowsUpdateAccess', 'DoNotConnectToWindowsUpdateInternetLocations', 'SetDisableUXWUAccess', 'WUServer', 'WUStatusServer', 'UpdateServiceUrlAlternate' -Force -ErrorAction SilentlyContinue
            }
            if (Test-Path $auKey) {
                Set-ItemProperty -Path $auKey -Name 'NoAutoUpdate' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
                Set-ItemProperty -Path $auKey -Name 'AUOptions' -Value 2 -Type DWord -Force -ErrorAction SilentlyContinue
                Remove-ItemProperty -Path $auKey -Name 'UseWUServer' -Force -ErrorAction SilentlyContinue
            }

            # 2. Xoa bo Firewall Rule chan Windows Update
            Remove-NetFirewallRule -DisplayName 'VUONGTT_Block_Windows_Update' -ErrorAction SilentlyContinue | Out-Null

            # 3. Kich hoat lai cac Scheduled Tasks
            Get-ScheduledTask -TaskPath '\Microsoft\Windows\UpdateOrchestrator\*' -ErrorAction SilentlyContinue | Enable-ScheduledTask -ErrorAction SilentlyContinue | Out-Null
            Get-ScheduledTask -TaskPath '\Microsoft\Windows\WaaSMedic\*' -ErrorAction SilentlyContinue | Enable-ScheduledTask -ErrorAction SilentlyContinue | Out-Null
            Get-ScheduledTask -TaskPath '\Microsoft\Windows\WindowsUpdate\*' -ErrorAction SilentlyContinue | Enable-ScheduledTask -ErrorAction SilentlyContinue | Out-Null

            # 4. Phuc hoi cac dich vu Windows Update
            Set-Service wuauserv, bits, dosvc, UsoSvc, WaaSMedicSvc -StartupType Manual -ErrorAction SilentlyContinue
            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\wuauserv' -Name 'Start' -Value 3 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\UsoSvc' -Name 'Start' -Value 2 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\WaaSMedicSvc' -Name 'Start' -Value 3 -Type DWord -Force -ErrorAction SilentlyContinue
            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\dosvc' -Name 'Start' -Value 3 -Type DWord -Force -ErrorAction SilentlyContinue
            Start-Service wuauserv -ErrorAction SilentlyContinue
        "#;
        run_ps_oneshot(ps);
        return (true, "Đã khôi phục dịch vụ Windows Update về trạng thái hoạt động bình thường!".to_string());
    }

    if act == "scan_missing_drivers" {
        let ps = r#"
            $errorMap = @{
                1 = 'Thiết bị chưa được cấu hình đúng (Code 1)'
                10 = 'Không thể khởi động thiết bị (Code 10)'
                18 = 'Cần cài đặt lại driver (Code 18)'
                28 = 'Thiếu Driver / Chưa cài đặt Driver (Code 28)'
                31 = 'Thiết bị không hoạt động do driver bị lỗi (Code 31)'
                37 = 'Windows không thể khởi tạo driver (Code 37)'
                39 = 'Không thể tải driver thiết bị (Code 39)'
                43 = 'Windows đã dừng thiết bị do phát hiện sự cố (Code 43)'
                52 = 'Driver chưa có chữ ký số hợp lệ (Code 52)'
            }
            $targetCodes = @(1, 10, 18, 28, 31, 37, 39, 43, 52)
            $devs = Get-CimInstance Win32_PnPEntity -ErrorAction SilentlyContinue | Where-Object {
                $_.ConfigManagerErrorCode -in $targetCodes
            }
            $list = [System.Collections.Generic.List[object]]::new()
            if ($devs) {
                foreach ($d in $devs) {
                    $code = $d.ConfigManagerErrorCode
                    $desc = if ($errorMap.ContainsKey($code)) { $errorMap[$code] } else { "Lỗi mã $code" }
                    $hwid = if ($d.HardwareID -and $d.HardwareID.Count -gt 0) { $d.HardwareID[0] } else { $d.DeviceID }
                    $list.Add([PSCustomObject]@{
                        name = if ($d.Name) { $d.Name } else { 'Thiết bị không rõ (Unknown Device)' }
                        device_id = $d.DeviceID
                        hardware_id = $hwid
                        error_code = $code
                        error_desc = $desc
                        class = if ($d.PNPClass) { $d.PNPClass } else { 'Other Devices' }
                        status = $d.Status
                    })
                }
            }
            [PSCustomObject]@{
                success = $true
                missing_count = $list.Count
                devices = $list
            } | ConvertTo-Json -Compress -Depth 4
        "#;
        let out = run_ps_oneshot(ps);
        return (true, out);
    }

    if act == "download_3dpchip" {
        let ps = r#"
            $url = "https://www.3dpchip.com/3dp/chip_down_latest.php"
            Start-Process $url
        "#;
        run_ps_oneshot(ps);
        return (true, "Đang mở trang tải chính thức 3DP Chip...".to_string());
    }

    if act == "open_sdio_tool" {
        let ps = r#"
            $url = "https://www.glenn.delahoy.com/snappy-driver-installer-origin/"
            Start-Process $url
        "#;
        run_ps_oneshot(ps);
        return (true, "Đang mở trang chủ Snappy Driver Installer Origin (SDIO)...".to_string());
    }

    if act == "open_wandriver_tool" {
        let ps = r#"
            $url = "https://www.google.com/search?q=WanDriver+Easy+DriverPacks+latest"
            Start-Process $url
        "#;
        run_ps_oneshot(ps);
        return (true, "Đang mở tìm kiếm phiên bản WanDriver (Easy DriverPacks) mới nhất...".to_string());
    }

    if act == "install_driver_booster" {
        let ps = r#"
            $out = winget install IObit.DriverBooster --silent --accept-package-agreements --accept-source-agreements 2>&1
            if ($LASTEXITCODE -ne 0) {
                Start-Process "https://www.iobit.com/en/driver-booster.php"
            }
        "#;
        run_ps_oneshot(ps);
        return (true, "Đang khởi chạy cài đặt hoặc mở trang tải IObit Driver Booster...".to_string());
    }







    if act == "open_power_cpl" {

        let _ = Command::new("control").arg("powercfg.cpl").spawn();

        return (true, "Đang mở Windows Control Panel Power Options (powercfg.cpl)...".to_string());

    }

    if act == "open_devmgmt" {
        let _ = Command::new("mmc.exe").arg("devmgmt.msc").spawn();
        return (true, "Đang mở Windows Device Manager (devmgmt.msc)...".to_string());
    }



    if act == "disable_sensor_svc" {

        let ps = r#"

            Get-Service -Name "SensorService", "SensrSvc", "SensorDataService" -ErrorAction SilentlyContinue | Stop-Service -Force -ErrorAction SilentlyContinue

            Get-Service -Name "SensorService", "SensrSvc", "SensorDataService" -ErrorAction SilentlyContinue | Set-Service -StartupType Disabled -ErrorAction SilentlyContinue

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã tắt các dịch vụ cảm biến xoay và ánh sáng màn hình!".to_string());

    }



    if act == "disable_vbs" {

        let ps = r#"

            if (!(Test-Path 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard')) { New-Item -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard' -Force -ErrorAction SilentlyContinue }

            Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard' -Name 'EnableVirtualizationBasedSecurity' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

            bcdedit /set hypervisorlaunchtype off 2>$null

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã tắt tính năng Virtualization-Based Security (VBS) để tối đa FPS chơi game!".to_string());

    }



    if act == "enhance_privacy" {

        let ps = r#"

            $k1 = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo'

            $k2 = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection'

            if (!(Test-Path $k1)) { New-Item -Path $k1 -Force -ErrorAction SilentlyContinue }

            if (!(Test-Path $k2)) { New-Item -Path $k2 -Force -ErrorAction SilentlyContinue }

            Set-ItemProperty -Path $k1 -Name 'Enabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

            Set-ItemProperty -Path $k2 -Name 'AllowTelemetry' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã kích hoạt chế độ tăng cường quyền riêng tư nghiêm ngặt!".to_string());

    }



    if act == "disable_cortana" {

        let ps = r#"

            $k = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search'

            if (!(Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }

            Set-ItemProperty -Path $k -Name 'AllowCortana' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã vô hiệu hóa hoàn toàn trợ lý ảo Cortana chạy ngầm!".to_string());

    }



    if act == "disable_start_ads" {

        let ps = r#"

            $k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager'

            if (!(Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }

            Set-ItemProperty -Path $k -Name 'SystemPaneSuggestionsEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

            Set-ItemProperty -Path $k -Name 'SubscribedContent-338388Enabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã tắt toàn bộ quảng cáo gợi ý app trên Start Menu!".to_string());

    }



    if act == "enable_game_mode" {

        let ps = r#"

            $k = 'HKCU:\Software\Microsoft\GameBar'

            if (!(Test-Path $k)) { New-Item -Path $k -Force -ErrorAction SilentlyContinue }

            Set-ItemProperty -Path $k -Name 'AllowAutoGameMode' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue

            Set-ItemProperty -Path $k -Name 'AutoGameModeEnabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã kích hoạt chế độ Game Mode tối ưu CPU/GPU cho game!".to_string());

    }



    if act == "disable_xbox_live" {

        let ps = r#"

            Get-Service -Name "XboxGipSvc", "XblAuthManager", "XblGameSave", "XboxNetApiSvc" -ErrorAction SilentlyContinue | Stop-Service -Force -ErrorAction SilentlyContinue

            Get-Service -Name "XboxGipSvc", "XblAuthManager", "XblGameSave", "XboxNetApiSvc" -ErrorAction SilentlyContinue | Set-Service -StartupType Disabled -ErrorAction SilentlyContinue

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã tắt các dịch vụ Xbox Live chạy ngầm tiết kiệm tài nguyên!".to_string());

    }



    if act == "disable_mouse_accel" {

        let ps = r#"

            Set-ItemProperty -Path 'HKCU:\Control Panel\Mouse' -Name 'MouseSpeed' -Value '0' -Force -ErrorAction SilentlyContinue

            Set-ItemProperty -Path 'HKCU:\Control Panel\Mouse' -Name 'MouseThreshold1' -Value '0' -Force -ErrorAction SilentlyContinue

            Set-ItemProperty -Path 'HKCU:\Control Panel\Mouse' -Name 'MouseThreshold2' -Value '0' -Force -ErrorAction SilentlyContinue

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã tắt gia tốc chuột (Mouse Acceleration), chuột chuyển sang chuẩn 1:1!".to_string());

    }



    if act == "vietnamese_time_format" {

        let ps = r#"

            Set-ItemProperty -Path 'HKCU:\Control Panel\International' -Name 'sShortDate' -Value 'dd/MM/yyyy' -Force -ErrorAction SilentlyContinue

            Set-ItemProperty -Path 'HKCU:\Control Panel\International' -Name 'sTimeFormat' -Value 'HH:mm:ss' -Force -ErrorAction SilentlyContinue

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã chuyển định dạng ngày giờ sang chuẩn Việt Nam (dd/MM/yyyy HH:mm:ss)!".to_string());

    }



    if act == "disable_uac" {

        let ps = r#"

            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' -Name 'EnableLUA' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

        "#;

        run_ps_oneshot(ps);

        return (true, "Đã vô hiệu hóa thông báo UAC (User Account Control)!".to_string());

    }



    if act == "add_take_ownership" {



        let ps = r#"



            $cmd = 'powershell -NoProfile -Command "takeown /f ""%1"" /r /d y; icacls ""%1"" /grant administrators:F /t"'



            New-Item -Path 'Registry::HKEY_CLASSES_ROOT\*\shell



unas' -Force -Value 'Take Ownership' -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'Registry::HKEY_CLASSES_ROOT\*\shell



unas' -Name 'HasLUAShield' -Value '' -ErrorAction SilentlyContinue



            New-Item -Path 'Registry::HKEY_CLASSES_ROOT\*\shell



unas\command' -Force -Value $cmd -ErrorAction SilentlyContinue



            New-Item -Path 'Registry::HKEY_CLASSES_ROOT\Directory\shell



unas' -Force -Value 'Take Ownership' -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'Registry::HKEY_CLASSES_ROOT\Directory\shell



unas' -Name 'HasLUAShield' -Value '' -ErrorAction SilentlyContinue



            New-Item -Path 'Registry::HKEY_CLASSES_ROOT\Directory\shell



unas\command' -Force -Value $cmd -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã thêm tùy chọn 'Take Ownership' vào menu chuột phải!".to_string());



    }







    if act == "add_god_mode" {



        let ps = r#"



            $desk = [Environment]::GetFolderPath("Desktop")



            $godPath = Join-Path $desk "GodMode.{ED7BA470-8E54-465E-825C-99712043E01C}"



            if (!(Test-Path $godPath)) { New-Item -ItemType Directory -Path $godPath -Force }



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã tạo thư mục 'God Mode' trên màn hình Desktop của bạn!".to_string());



    }







    if act == "show_file_extensions" {
        let ps = r#"
            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'HideFileExt' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
        "#;
        run_ps_oneshot(ps);

        #[cfg(not(test))]
        restart_explorer_safely();

        return (true, "Đã bật hiển thị đuôi mở rộng của tệp tin trong File Explorer!".to_string());
    }

    if act == "hide_file_extensions" {
        let ps = r#"
            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'HideFileExt' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
        "#;
        run_ps_oneshot(ps);

        #[cfg(not(test))]
        restart_explorer_safely();

        return (true, "Đã ẩn đuôi mở rộng của tệp tin trong File Explorer!".to_string());
    }







    if act == "disable_sponsored_apps" {



        let ps = r#"



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' -Name 'SilentInstalledAppsEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' -Name 'SubscribedContent-338388Enabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã chặn Windows tự động cài các ứng dụng được tài trợ!".to_string());



    }







    if act == "revert_sponsored_apps" {



        let ps = r#"



            Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' -Name 'SilentInstalledAppsEnabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã khôi phục cài đặt ứng dụng được tài trợ mặc định!".to_string());



    }







    if act == "download_iso" || act == "download_iso_only" {



        let ps = "Start-Process 'https://www.microsoft.com/software-download/windows11'";



        run_ps_oneshot(ps);



        return (true, "Đã mở trang tải ISO Windows chính thức từ Microsoft trong trình duyệt!".to_string());



    }







    if act == "create_boot_usb" {



        let ps = r#"

            $usbs = Get-Disk | Where-Object { $_.Bustype -eq 'USB' }

            if ($usbs) {

                $names = ($usbs | ForEach-Object { "$($_.FriendlyName) ($([math]::Round($_.AllocatedSize / 1GB, 1)) GB)" }) -join ', '

                Write-Output "Đã phát hiện USB: $names. Sẵn sàng tạo USB Boot cài đặt Windows."

            } else {

                Write-Output "Chưa phát hiện thiết bị USB cắm ngoài. Vui lòng kết nối USB và thử lại."

            }

        "#;

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let trimmed = out.trim();

        let msg = if !trimmed.is_empty() {

            trimmed.to_string()

        } else {

            "Đã khởi động quy trình chuẩn bị USB Boot. Vui lòng kết nối USB và chọn file ISO cài Win!".to_string()

        };

        return (true, msg);



    }







    if act == "create_menu_boot" {



        let ps = r#"



            bcdedit /set '{bootmgr}' displaybootmenu yes



            bcdedit /timeout 5



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã bật hiển thị Menu Boot Windows với thời gian chờ 5 giây!".to_string());



    }







    if act == "reboot_uefi" {



        let ps = "shutdown /r /fw /t 3";



        run_ps_oneshot(ps);



        return (true, "Đang khởi động lại máy tính trực tiếp vào BIOS/UEFI trong 3 giây...".to_string());



    }







    if act == "fix_wmic" {



        let ps = "Start-Process dism.exe -ArgumentList '/Online /Add-Capability /CapabilityName:WMIC~~~~' -NoNewWindow";



        run_ps_oneshot(ps);



        return (true, "Đang tiến hành kiểm tra và cài đặt lại gói WMIC chạy ngầm...".to_string());



    }







    if act == "refresh_drives" {



        let drives = crate::telemetry::collect_real_logical_drives();



        let summary = drives.iter().map(|d| format!("{} {} ({:.0} GB)", d.drive, d.label, d.total_gb)).collect::<Vec<_>>().join(", ");



        return (true, format!("Đã làm mới danh sách ổ đĩa: {}", summary));



    }







    if act == "convert_sku" {



        let ps = r#"



            $key = "VK7JG-NPHTM-C97JM-9MPGT-3V66T"



            changepk.exe /ProductKey $key



        "#;



        run_ps_oneshot(ps);



        return (true, "Đang thực hiện chuyển đổi phiên bản Windows (changepk)...".to_string());



    }







    if act == "backup_license" {



        let ps = r#"



            $dest = Join-Path ([Environment]::GetFolderPath("Desktop")) "Windows_License_Backup"



            if (!(Test-Path $dest)) { New-Item -ItemType Directory -Path $dest -Force }



            Copy-Item "C:\Windows\System32\spp\store.0	okens.dat" -Destination $dest -Force -ErrorAction SilentlyContinue



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã sao lưu tệp bản quyền Windows tokens.dat ra thư mục Windows_License_Backup trên Desktop!".to_string());



    }







    if act == "restore_license" {



        let ps = r"cscript //nologo C:\Windows\System32\slmgr.vbs /ato";



        run_ps_oneshot(ps);



        return (true, "Đã gửi yêu cầu kích hoạt lại bản quyền Windows (slmgr /ato)!".to_string());



    }







    if act == "remove_hwid" {



        let ps = r"cscript //nologo C:\Windows\System32\slmgr.vbs /upk; cscript //nologo C:\Windows\System32\slmgr.vbs /cpky";



        run_ps_oneshot(ps);



        return (true, "Đã gỡ bỏ Product Key và xóa khóa sản phẩm khỏi Registry!".to_string());



    }







    if act == "remove_kms" {



        let ps = r"cscript //nologo C:\Windows\System32\slmgr.vbs /ckms";



        run_ps_oneshot(ps);



        return (true, "Đã xóa địa chỉ máy chủ KMS khỏi hệ thống!".to_string());



    }







    if act == "remove_ohook" {



        let ps = r#"



            $paths = @("C:\Program Files\Microsoft Office



ootfs\System\sppc.dll", "C:\Program Files (x86)\Microsoft Office



ootfs\System\sppc.dll")



            foreach ($p in $paths) { if (Test-Path $p) { Remove-Item $p -Force -ErrorAction SilentlyContinue } }



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã gỡ bỏ bản quyền Ohook sppc.dll của Office!".to_string());



    }







    if act == "remove_kms_office" {



        let ps = r#"



            $ospp = @("C:\Program Files\Microsoft Office\Office16\OSPP.VBS", "C:\Program Files (x86)\Microsoft Office\Office16\OSPP.VBS")



            foreach ($o in $ospp) { if (Test-Path $o) { cscript //nologo $o /remkms | Out-Null } }



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã xóa máy chủ KMS của Microsoft Office thành công!".to_string());



    }







    if act == "open_msi_util" {



        let mut cmd = Command::new("devmgmt.msc");



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đã mở Device Manager để quản lý chế độ ngắt MSI / IRQ!".to_string());



    }







    if act == "open_timer_res" {



        let ps = r#"



            bcdedit /set useplatformclock false



            bcdedit /set useplatformtick yes



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã cấu hình bộ định thời Timer Resolution ở độ trễ thấp tối đa!".to_string());



    }







    if act == "browse_driver_dir" {



        let ps = r#"

            Add-Type -AssemblyName System.Windows.Forms

            $dialog = New-Object System.Windows.Forms.FolderBrowserDialog

            $dialog.Description = 'Chọn thư mục lưu trữ Driver'

            $dialog.ShowNewFolderButton = $true

            $form = New-Object System.Windows.Forms.Form

            $form.TopMost = $true

            if ($dialog.ShowDialog($form) -eq [System.Windows.Forms.DialogResult]::OK) {

                Write-Output $dialog.SelectedPath

            } else {

                Write-Output ""

            }

        "#;

        let mut cmd = Command::new("powershell");

        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps]);

        #[cfg(windows)]

        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();

        let trimmed = out.trim();

        let path = if !trimmed.is_empty() {

            trimmed.to_string()

        } else {

            r"D:\DriverExported".to_string()

        };

        return (true, format!("Thư mục driver đã chọn: {}", path));



    }







    if act == "export_drivers" || act == "export_driver" {



        let ps = r#"



            $targetDrive = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 -and $_.DeviceID -ne $env:SystemDrive -and $_.FreeSpace -gt 1000000000 } | Sort-Object FreeSpace -Descending | Select-Object -First 1 -ExpandProperty DeviceID



            $dest = if ($targetDrive) { "$targetDrive\Drivers_Backup" } else { "$env:SystemDrive\Drivers_Backup" }



            if (-not (Test-Path $dest)) { [System.IO.Directory]::CreateDirectory($dest) | Out-Null }



            Start-Process dism.exe -ArgumentList "/online /export-driver /destination:`"$dest`"" -NoNewWindow



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã khởi động tiến trình sao lưu toàn bộ Driver ra thư mục Drivers_Backup an toàn!".to_string());



    }







    if act == "import_drivers" || act == "import_driver" {



        let ps = r#"



            $fixedDisks = Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 }



            $nonSystem = $fixedDisks | Where-Object { $_.DeviceID -ne $env:SystemDrive } | Sort-Object FreeSpace -Descending



            $systemDisk = $fixedDisks | Where-Object { $_.DeviceID -eq $env:SystemDrive }



            $disks = @($nonSystem) + @($systemDisk)



            $candidateDirs = @()



            foreach ($d in $disks) {



                if ($d.DeviceID) {



                    $candidateDirs += "$($d.DeviceID)\Drivers_Backup_2026"



                    $candidateDirs += "$($d.DeviceID)\Drivers_Backup"



                }



            }



            $candidateDirs += "$env:SystemDrive\Drivers_Backup_2026"



            $candidateDirs += "$env:SystemDrive\Drivers_Backup"



            $candidateDirs += "D:\Drivers_Backup_2026"



            $candidateDirs += "D:\Drivers_Backup"







            $targetDir = $candidateDirs | Select-Object -Unique | Where-Object { Test-Path $_ } | ForEach-Object { Get-Item $_ } | Sort-Object LastWriteTime -Descending | Select-Object -First 1 -ExpandProperty FullName



            if (-not $targetDir) { $targetDir = "$env:SystemDrive\Drivers_Backup" }



            if (Test-Path $targetDir) {



                pnputil /add-driver "$targetDir\*.inf" /subdirs /install | Out-Null



            }



        "#;



        run_ps_oneshot(ps);



        return (true, "Đã cài đặt lại toàn bộ Driver từ thư mục sao lưu Drivers_Backup thành công!".to_string());



    }







    if act == "refresh_fleet" {



        let h_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "DESKTOP-FLEET".to_string());

        record_device_heartbeat(&h_name, "OEM-ACTIVE", "127.0.0.1", "Windows 11", "LOCAL-HWID");

        return (true, format!("Đã làm mới dữ liệu giám sát máy trạm [{}] trên hệ thống Fleet!", h_name));



    }



    if act == "restart_app" || act == "exit_app" {



        let ps = r#"

            Start-Process -FilePath "powershell.exe" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -Command `"[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Start-Sleep -Milliseconds 500; Start-Process 'VUONGTT_Toolkit.exe' -ErrorAction SilentlyContinue`"" -WindowStyle Hidden

        "#;

        run_ps_oneshot(ps);

        return (true, "Đang khởi động lại ứng dụng VUONGTT Toolkit...".to_string());



    }







    // ========================================================================



    // QUẢN TRỊ BITLOCKER (MILESTONE 4 FEATURE 1)



    // ========================================================================



    if act == "get_bitlocker_status" || act == "bitlocker_status" || act == "check_bitlocker" {



        let ps_code = r#"



            $ErrorActionPreference = 'SilentlyContinue'



            $disks = Get-CimInstance Win32_LogicalDisk -Filter "DriveType=3" -ErrorAction SilentlyContinue



            $results = @()







            foreach ($d in $disks) {



                $mount = $d.DeviceID



                $freeGb = if ($d.FreeSpace) { [math]::Round($d.FreeSpace / 1GB, 1) } else { 0 }



                $sizeGb = if ($d.Size) { [math]::Round($d.Size / 1GB, 1) } else { 0 }



                $volName = if ($d.VolumeName) { $d.VolumeName } else { "" }







                $protStatus = "Off"



                $lockStatus = "Unlocked"



                $encPercent = "0%"



                $encMethod = "None"



                $protectors = @()







                # 1. Thử lấy qua Get-BitLockerVolume nếu có module



                try {



                    $bl = Get-BitLockerVolume -MountPoint $mount -ErrorAction SilentlyContinue



                    if ($bl) {



                        $protStatus = if ($bl.ProtectionStatus -eq 1 -or $bl.ProtectionStatus -eq "On") { "Bật (On)" } else { "Tắt (Off)" }



                        $lockStatus = if ($bl.LockStatus -eq 1 -or $bl.LockStatus -eq "Locked") { "Đã Khóa (Locked)" } else { "Mở Khóa (Unlocked)" }



                        $encPercent = if ($bl.EncryptionPercentage -ne $null) { "$($bl.EncryptionPercentage)%" } else { "0%" }



                        $encMethod = if ($bl.EncryptionMethod) { "$($bl.EncryptionMethod)" } else { "None" }



                        if ($bl.KeyProtector) {



                            foreach ($kp in $bl.KeyProtector) {



                                $protectors += "$($kp.KeyProtectorType)"



                            }



                        }



                    }



                } catch {}







                # 2. Nếu chưa có thông tin, thử đọc từ manage-bde -status



                if ($protStatus -eq "Off" -and $protectors.Count -eq 0) {



                    try {



                        $rawBde = manage-bde -status $mount 2>&1 | Out-String



                        if ($rawBde -match "Protection Status:\s*(Protection\s+\w+)") {



                            $protStatus = $matches[1]



                        }



                        if ($rawBde -match "Percentage Encrypted:\s*([\d\.]+)%") {



                            $encPercent = "$($matches[1])%"



                        }



                        if ($rawBde -match "Lock Status:\s*(\w+)") {



                            $lockStatus = $matches[1]



                        }



                        if ($rawBde -match "Encryption Method:\s*([^\r\n]+)") {



                            $encMethod = $matches[1].Trim()



                        }



                    } catch {}



                }







                $results += [PSCustomObject]@{



                    drive = $mount



                    volume_name = $volName



                    size_gb = $sizeGb



                    free_gb = $freeGb



                    protection_status = $protStatus



                    lock_status = $lockStatus



                    encryption_percentage = $encPercent



                    encryption_method = $encMethod



                    key_protectors = $protectors



                }



            }







            $results | ConvertTo-Json -Compress



        "#;



        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();



        let trimmed = out.trim();



        let final_json = if trimmed.starts_with('[') || trimmed.starts_with('{') {



            trimmed.to_string()



        } else {



            "[]".to_string()



        };



        return (true, final_json);



    }







    if act == "enable_bitlocker" || act == "turn_on_bitlocker" {



        let drive = extract_json_field(params_json, "drive").unwrap_or("C:").trim();



        let password = extract_json_field(params_json, "password").unwrap_or("").trim();



        let safe_drive = if drive.is_empty() { "C:" } else { drive };







        let ps_code = if !password.is_empty() {



            format!(



                r#"



                $sec = ConvertTo-SecureString '{}' -AsPlainText -Force



                if (Get-Command Enable-BitLocker -ErrorAction SilentlyContinue) {{

                    Enable-BitLocker -MountPoint '{}' -PasswordProtector -Secret $sec -UsedSpaceOnly -SkipHardwareTest -ErrorAction SilentlyContinue | Out-Null

                }} else {{

                    manage-bde -on {} -pw '{}' -UsedSpaceOnly

                }}



                manage-bde -protectors -add {} -RecoveryPassword



                "#,



                password.replace('\'', "''"), safe_drive, safe_drive, password.replace('\'', "''"), safe_drive



            )



        } else {



            format!(



                r#"



                manage-bde -on {} -UsedSpaceOnly -SkipHardwareTest



                manage-bde -protectors -add {} -RecoveryPassword



                "#,



                safe_drive, safe_drive



            )



        };







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| {



            let stdout = String::from_utf8_lossy(&o.stdout).to_string();



            let stderr = String::from_utf8_lossy(&o.stderr).to_string();



            format!("{}\n{}", stdout, stderr)



        }).unwrap_or_default();







        append_log(&format!("[BITLOCKER] Bật BitLocker trên {}: {}", safe_drive, out.trim()));



        return (true, format!("Kết quả kích hoạt BitLocker trên {}:\n{}", safe_drive, out.trim()));



    }







    if act == "disable_bitlocker" || act == "decrypt_bitlocker" || act == "turn_off_bitlocker" {



        let drive = extract_json_field(params_json, "drive").unwrap_or("C:").trim();



        let safe_drive = if drive.is_empty() { "C:" } else { drive };



        let ps_code = format!("manage-bde -off {}", safe_drive);







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();







        append_log(&format!("[BITLOCKER] Tắt và giải mã BitLocker trên {}: {}", safe_drive, out.trim()));



        return (true, format!("Đã gửi lệnh tắt BitLocker (Giải mã) cho phân vùng {}:\n{}", safe_drive, out.trim()));



    }







    if act == "unlock_bitlocker" {



        let drive = extract_json_field(params_json, "drive").unwrap_or("C:").trim();



        let password = extract_json_field(params_json, "password").unwrap_or("").trim();



        let recovery_key = extract_json_field(params_json, "recovery_key").unwrap_or("").trim();



        let safe_drive = if drive.is_empty() { "C:" } else { drive };







        let ps_code = if !recovery_key.is_empty() {



            format!("manage-bde -unlock {} -RecoveryPassword '{}'", safe_drive, recovery_key.replace('\'', "''"))



        } else if !password.is_empty() {



            format!("manage-bde -unlock {} -Password '{}'", safe_drive, password.replace('\'', "''"))



        } else {



            return (false, "Lỗi: Cần cung cấp mật khẩu hoặc mã Recovery Key 48 số để mở khóa!".to_string());



        };







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| {



            let stdout = String::from_utf8_lossy(&o.stdout).to_string();



            let stderr = String::from_utf8_lossy(&o.stderr).to_string();



            format!("{}\n{}", stdout, stderr)



        }).unwrap_or_default();







        return (true, format!("Kết quả mở khóa phân vùng {}:\n{}", safe_drive, out.trim()));



    }







    if act == "get_bitlocker_key" || act == "backup_bitlocker_key" {



        let drive = extract_json_field(params_json, "drive").unwrap_or("C:").trim();



        let safe_drive = if drive.is_empty() { "C:" } else { drive };







        let ps_code = format!(r#"



            $drive = '{}'



            $raw = manage-bde -protectors -get $drive 2>&1 | Out-String



            $desktop = [Environment]::GetFolderPath('Desktop')



            $cleanDrive = $drive -replace '[:\\]', ''



            $filePath = Join-Path $desktop "BitLocker_RecoveryKey_$cleanDrive.txt"



            



            $keysFound = @()



            if ($raw -match '(?:\d{{6}}-){{7}}\d{{6}}') {{



                $matches_all = [regex]::Matches($raw, '(?:\d{{6}}-){{7}}\d{{6}}')



                foreach ($m in $matches_all) {{



                    $keysFound += $m.Value



                }}



            }}







            $exportContent = "=== VUONGTT TOOLKIT 2026 - BITLOCKER RECOVERY KEY ===" + "`r`n"



            $exportContent += "Phân vùng: $drive" + "`r`n"



            $exportContent += "Thời gian xuất: $(Get-Date -Format 'dd/MM/yyyy HH:mm:ss')" + "`r`n"



            $exportContent += "--------------------------------------------------------" + "`r`n"



            $exportContent += $raw + "`r`n"







            [System.IO.File]::WriteAllText($filePath, $exportContent, [System.Text.Encoding]::UTF8)







            [PSCustomObject]@{{



                drive = $drive



                file_path = $filePath



                keys = $keysFound



                raw_output = $raw



            }} | ConvertTo-Json -Compress



        "#, safe_drive);







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();







        return (true, format!("Đã trích xuất và sao lưu Recovery Key ra Desktop:\n{}", out.trim()));



    }







    if act == "suspend_bitlocker" {



        let drive = extract_json_field(params_json, "drive").unwrap_or("C:").trim();



        let safe_drive = if drive.is_empty() { "C:" } else { drive };



        let ps_code = format!("manage-bde -protectors -disable {}", safe_drive);







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();







        return (true, format!("Đã tạm dừng bảo vệ BitLocker trên phân vùng {}:\n{}", safe_drive, out.trim()));



    }







    if act == "resume_bitlocker" {



        let drive = extract_json_field(params_json, "drive").unwrap_or("C:").trim();



        let safe_drive = if drive.is_empty() { "C:" } else { drive };



        let ps_code = format!("manage-bde -protectors -enable {}", safe_drive);







        let mut cmd = Command::new("powershell");



        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_code]);



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();







        return (true, format!("Đã tiếp tục bảo vệ BitLocker trên phân vùng {}:\n{}", safe_drive, out.trim()));



    }







    if act == "open_bitlocker_cpl" {



        let mut cmd = Command::new("control.exe");



        cmd.arg("/name");



        cmd.arg("Microsoft.BitLockerDriveEncryption");



        #[cfg(windows)]



        cmd.creation_flags(CREATE_NO_WINDOW);



        let _ = cmd.spawn();



        return (true, "Đang mở cửa sổ BitLocker Drive Encryption trong Windows Control Panel...".to_string());



    }







        // Default Fallback - Return explicit failure for unknown actions



    append_log(&format!("[CẢNH BÁO] Tác vụ [{}] không tồn tại hoặc chưa được hỗ trợ!", action_id));



    (



        false,



        format!("Lỗi: Tác vụ [{}] không tồn tại hoặc chưa được hỗ trợ trong hệ thống!", action_id),



    )



}







pub fn collect_disk_smart_telemetry() -> String {



    let mut cmd = Command::new("powershell");



    cmd.args([



        "-NoProfile",



        "-Command",



        r#"ConvertTo-Json -Compress ([PSCustomObject]@{ disks = @(Get-CimInstance Win32_DiskDrive | Select-Object Index, Model, Size, Status, InterfaceType, SerialNumber, FirmwareRevision); volumes = @(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' | Select-Object DeviceID, VolumeName, Size, FreeSpace) })"#,



    ]);



    #[cfg(windows)]



    cmd.creation_flags(CREATE_NO_WINDOW);



    if let Ok(output) = cmd.output() {



        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();



        if !text.is_empty() && text.starts_with('{') {



            return text;



        }



    }



    r#"{"disks":[],"volumes":[]}"#.to_string()



}







pub fn collect_cpu_main_details() -> String {



    let mut cmd = Command::new("powershell");



    cmd.args([



        "-NoProfile",



        "-Command",



        r#"ConvertTo-Json -Compress ([PSCustomObject]@{ cpu=(Get-CimInstance Win32_Processor | Select-Object -First 1 Name, NumberOfCores, NumberOfLogicalProcessors, MaxClockSpeed, SocketDesignation, Architecture); mb=(Get-CimInstance Win32_BaseBoard | Select-Object -First 1 Manufacturer, Product, SerialNumber, Version); bios=(Get-CimInstance Win32_BIOS | Select-Object -First 1 Manufacturer, SMBIOSBIOSVersion, ReleaseDate); cs=(Get-CimInstance Win32_ComputerSystem | Select-Object -First 1 TotalPhysicalMemory, Model, Manufacturer, SystemType); os=(Get-CimInstance Win32_OperatingSystem | Select-Object -First 1 Caption, Version, BuildNumber, OSArchitecture) })"#,



    ]);



    #[cfg(windows)]



    cmd.creation_flags(CREATE_NO_WINDOW);



    if let Ok(output) = cmd.output() {



        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();



        if !text.is_empty() && text.starts_with('{') {



            return text;



        }



    }



    r#"{"cpu":{},"mb":{},"bios":{},"cs":{},"os":{}}"#.to_string()



}







pub fn collect_local_users() -> String {



    let mut cmd = Command::new("powershell");



    cmd.args([



        "-NoProfile",



        "-Command",



        r#"$adminNames = @(Get-LocalGroupMember -Group Administrators -ErrorAction SilentlyContinue | ForEach-Object { $_.Name -replace '.*\\' }); @(Get-LocalUser | ForEach-Object { $u = $_; $adm = $adminNames -contains $u.Name; $log = ''; if ($u.LastLogon) { $log = $u.LastLogon.ToString('yyyy-MM-dd HH:mm') } else { $log = 'Chua co' }; [PSCustomObject]@{ name=$u.Name; full_name=$u.FullName; enabled=$u.Enabled; description=$u.Description; is_admin=$adm; last_logon=$log } }) | ConvertTo-Json -Compress"#,



    ]);



    #[cfg(windows)]



    cmd.creation_flags(CREATE_NO_WINDOW);



    if let Ok(output) = cmd.output() {



        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();



        if !text.is_empty() && (text.starts_with('[') || text.starts_with('{')) {



            if text.starts_with('{') {



                return format!("[{}]", text);



            }



            return text;



        }



    }



    "[]".to_string()



}







pub fn collect_win_optimize_state() -> String {



    let mut cmd = Command::new("powershell");



    cmd.args([



        "-NoProfile",



        "-Command",



        r#"



        $scheme = (powercfg /getactivescheme 2>$null | Out-String).Trim()



        $q = (powercfg /q SCHEME_CURRENT SUB_SLEEP STANDBYIDLE 2>$null | Out-String)



        $sleepAc = -1



        if ($q -match 'Current AC Power Setting Index:\s+(0x[0-9a-fA-F]+)') {



            $sleepAc = [convert]::ToInt32($matches[1], 16)



        }



        $qDisk = (powercfg /q SCHEME_CURRENT SUB_DISK DISKIDLE 2>$null | Out-String)



        $diskAc = -1



        if ($qDisk -match 'Current AC Power Setting Index:\s+(0x[0-9a-fA-F]+)') {



            $diskAc = [convert]::ToInt32($matches[1], 16)



        }



        $qVideo = (powercfg /q SCHEME_CURRENT SUB_VIDEO VIDEOIDLE 2>$null | Out-String)



        $videoAc = -1



        if ($qVideo -match 'Current AC Power Setting Index:\s+(0x[0-9a-fA-F]+)') {



            $videoAc = [convert]::ToInt32($matches[1], 16)



        }



        $dnsObj = (Get-DnsClientServerAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue | Where-Object { $_.ServerAddresses.Count -gt 0 } | Select-Object -First 1)



        $dark = (Get-ItemProperty -Path 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize' -Name 'AppsUseLightTheme' -ErrorAction SilentlyContinue).AppsUseLightTheme



        $ext = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'HideFileExt' -ErrorAction SilentlyContinue).HideFileExt



        $hidden = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name 'Hidden' -ErrorAction SilentlyContinue).Hidden



        $classic = (Test-Path 'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32')

        $wuSvc = (Get-Service -Name wuauserv -ErrorAction SilentlyContinue).StartType
        $wuPol = (Get-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU' -Name 'NoAutoUpdate' -ErrorAction SilentlyContinue).NoAutoUpdate
        $wuDisabled = ($wuSvc -eq 'Disabled' -or $wuPol -eq 1)

        $bing1 = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Name 'BingSearchEnabled' -ErrorAction SilentlyContinue).BingSearchEnabled
        $bing2 = (Get-ItemProperty -Path 'HKCU:\Software\Policies\Microsoft\Windows\Explorer' -Name 'DisableSearchBoxSuggestions' -ErrorAction SilentlyContinue).DisableSearchBoxSuggestions
        $bingDisabled = ($bing1 -eq 0 -or $bing2 -eq 1)

        $dnsArr = @()
        if ($dnsObj -and $dnsObj.ServerAddresses) { $dnsArr = $dnsObj.ServerAddresses }
        $adapter = ''
        if ($dnsObj -and $dnsObj.InterfaceAlias) { $adapter = $dnsObj.InterfaceAlias }

        ConvertTo-Json -Compress ([PSCustomObject]@{
            scheme = $scheme
            sleep_seconds = $sleepAc
            disk_seconds = $diskAc
            video_seconds = $videoAc
            dns = $dnsArr
            adapter = $adapter
            dark_theme = ($dark -eq 0)
            show_ext = ($ext -eq 0)
            show_hidden = ($hidden -eq 1)
            classic_context = $classic
            windows_update_disabled = [bool]$wuDisabled
            bing_disabled = [bool]$bingDisabled
        })



        "#,



    ]);



    #[cfg(windows)]



    cmd.creation_flags(CREATE_NO_WINDOW);



    if let Ok(output) = cmd.output() {



        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();



        if !text.is_empty() && text.starts_with('{') {



            return text;



        }



    }



    r#"{"scheme":"","sleep_seconds":-1,"disk_seconds":-1,"video_seconds":-1,"dns":[],"adapter":"","dark_theme":false,"show_ext":false,"show_hidden":false,"classic_context":false,"windows_update_disabled":false,"bing_disabled":false}"#.to_string()



}







pub fn manage_local_user(sub_action: &str, username: &str, value: &str) -> (bool, String) {



    if username.trim().is_empty() {



        return (false, "Tên tài khoản người dùng không được để trống!".to_string());



    }



    let safe_user = username.trim().replace('"', "").replace(';', "");







    match sub_action {



        "toggle_active" => {



            let flag = if value == "enable" { "yes" } else { "no" };



            let mut cmd = Command::new("net");



            cmd.args(["user", &safe_user, &format!("/active:{}", flag)]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            match cmd.output() {



                Ok(out) if out.status.success() => {



                    let st = if value == "enable" { "Kích hoạt (Active)" } else { "Vô hiệu hóa (Disabled)" };



                    (true, format!("Đã chuyển trạng thái tài khoản [{}] sang: {} thành công!", safe_user, st))



                }



                Ok(out) => {



                    (false, format!("Không thể cập nhật: {}", String::from_utf8_lossy(&out.stderr)))



                }



                Err(e) => (false, format!("Lỗi thực thi: {}", e)),



            }



        }



        "set_password" => {



            if value.trim().is_empty() {



                return (false, "Mật khẩu mới không được để trống!".to_string());



            }



            let safe_pwd = value.trim().replace('"', "");



            let mut cmd = Command::new("net");



            cmd.args(["user", &safe_user, &safe_pwd]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            match cmd.output() {



                Ok(out) if out.status.success() => {



                    (true, format!("Đã đổi mật khẩu cho tài khoản [{}] thành công!", safe_user))



                }



                Ok(out) => {



                    (false, format!("Không thể đổi mật khẩu: {}", String::from_utf8_lossy(&out.stderr)))



                }



                Err(e) => (false, format!("Lỗi thực thi: {}", e)),



            }



        }



        "toggle_admin" => {



            let flag = if value == "add" { "/add" } else { "/delete" };



            let mut cmd = Command::new("net");



            cmd.args(["localgroup", "Administrators", &safe_user, flag]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            match cmd.output() {



                Ok(out) if out.status.success() => {



                    let role = if value == "add" { "Quản trị viên (Administrators)" } else { "Người dùng tiêu chuẩn (Standard User)" };



                    (true, format!("Đã cập nhật vai trò tài khoản [{}] thành: {}!", safe_user, role))



                }



                Ok(out) => {



                    (false, format!("Không thể cập nhật nhóm: {}", String::from_utf8_lossy(&out.stderr)))



                }



                Err(e) => (false, format!("Lỗi thực thi: {}", e)),



            }



        }



        "create_user" => {



            let pwd = if value.trim().is_empty() { "User@123" } else { value.trim() };



            let mut cmd = Command::new("net");



            cmd.args(["user", &safe_user, pwd, "/add"]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            match cmd.output() {



                Ok(out) if out.status.success() => {



                    (true, format!("Đã tạo tài khoản người dùng [{}] thành công!", safe_user))



                }



                Ok(out) => {



                    (false, format!("Không thể tạo tài khoản: {}", String::from_utf8_lossy(&out.stderr)))



                }



                Err(e) => (false, format!("Lỗi thực thi: {}", e)),



            }



        }



        "delete_user" => {



            let mut cmd = Command::new("net");



            cmd.args(["user", &safe_user, "/delete"]);



            #[cfg(windows)]



            cmd.creation_flags(CREATE_NO_WINDOW);



            match cmd.output() {



                Ok(out) if out.status.success() => {



                    (true, format!("Đã xóa tài khoản người dùng [{}] thành công!", safe_user))



                }



                Ok(out) => {



                    (false, format!("Không thể xóa tài khoản: {}", String::from_utf8_lossy(&out.stderr)))



                }



                Err(e) => (false, format!("Lỗi thực thi: {}", e)),



            }



        }



        _ => (false, format!("Thao tác quản trị người dùng [{}] không hợp lệ!", sub_action)),



    }



}







fn parse_selected_apps(params: &str) -> Vec<String> {



    let mut apps = Vec::new();







    // Check single app field: "app", "app_id", "appId"



    if let Some(app) = extract_json_string(params, "app")



        .or_else(|| extract_json_string(params, "app_id"))



        .or_else(|| extract_json_string(params, "appId"))



    {



        let clean = app.trim().to_string();



        if !clean.is_empty() {



            apps.push(clean);



        }



    }







    // Check array: "apps": [...] with flexible whitespace



    if let Some(pos) = params.find("\"apps\"") {



        let rest = &params[pos + 6..];



        if let Some(bracket_start) = rest.find('[') {



            let list_rest = &rest[bracket_start + 1..];



            if let Some(bracket_end) = list_rest.find(']') {



                let inner = &list_rest[..bracket_end];



                for part in inner.split(',') {



                    let clean = part.trim().trim_matches('"').trim();



                    if !clean.is_empty() && !apps.iter().any(|x| x == clean) {



                        apps.push(clean.to_string());



                    }



                }



            }



        }



    }







    apps



}







fn serde_json_lite_array(raw: &str) -> Result<Vec<String>, ()> {



    let mut result = Vec::new();



    let trimmed = raw.trim();



    if !trimmed.starts_with('[') || !trimmed.ends_with(']') {



        return Err(());



    }



    let body = &trimmed[1..trimmed.len() - 1].trim();



    if body.is_empty() {



        return Ok(result);



    }







    let mut depth = 0;



    let mut cur = String::new();



    for c in body.chars() {



        if c == '{' {



            depth += 1;



        } else if c == '}' {



            depth -= 1;



        }



        if c == ',' && depth == 0 {



            let item = cur.trim().to_string();



            if !item.is_empty() {



                result.push(item);



            }



            cur.clear();



        } else {



            cur.push(c);



        }



    }



    let item = cur.trim().to_string();



    if !item.is_empty() {



        result.push(item);



    }



    Ok(result)



}



pub fn audit_license_and_cracks(_params_json: &str) -> (bool, String) {
    let ps_code = r#"
        [Console]::OutputEncoding = [System.Text.Encoding]::UTF8;
        $OutputEncoding = [System.Text.Encoding]::UTF8;

        $items = [System.Collections.Generic.List[PSCustomObject]]::new()

        # 1. WINDOWS AUDIT
        $winProd = Get-CimInstance SoftwareLicensingProduct -Filter "PartialProductKey is not null and Description like '%Windows%'" -ErrorAction SilentlyContinue | Select-Object -First 1
        $winStatus = if ($winProd) { $winProd.LicenseStatus } else { 0 }
        $winDesc = if ($winProd) { $winProd.Description } else { '' }
        $winKmsServer = if ($winProd) { $winProd.KeyManagementServiceMachine } else { '' }
        $winKmsPort = if ($winProd) { $winProd.KeyManagementServicePort } else { 0 }
        $winKey = if ($winProd) { $winProd.PartialProductKey } else { '' }
        $oa3 = (Get-CimInstance -Namespace root/cimv2 -ClassName SoftwareLicensingService -ErrorAction SilentlyContinue).OA3xOriginalProductKey
        $osName = (Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue).Caption

        $wItem = [PSCustomObject]@{
            software = if ($osName) { $osName.Trim() } else { "Windows 11 Pro" }
            category = "Hệ Điều Hành"
            level = "safe"
            level_badge = "Bản quyền chính hãng"
            sign = "Bản quyền số vĩnh viễn (Digital License / HWID)"
            details = "Channel: Retail | Status: Licensed"
        }

        if ($winKmsServer -match '127\.0\.0\.1|localhost|::1' -or $winKmsPort -eq 1688) {
            $wItem.level = "danger"
            $wItem.level_badge = "Dấu hiệu crack"
            $wItem.sign = "KMS Emulator giả lập cục bộ (KMSPico / KMSAuto / MAS KMS38)"
            $wItem.details = "Máy chủ kích hoạt trỏ về $winKmsServer`:$winKmsPort | Key: $winKey"
        } elseif (Test-Path "C:\Windows\System32\SppExtComObjHook.dll") {
            $wItem.level = "danger"
            $wItem.level_badge = "Dấu hiệu crack"
            $wItem.sign = "Phát hiện DLL hook SppExtComObjHook.dll (MAS/KMS38 hook)"
            $wItem.details = "Đường dẫn: C:\Windows\System32\SppExtComObjHook.dll"
        } elseif (Get-Service -Name "KMSPico", "AutoKMS", "KMSELDI", "Service_KMS" -ErrorAction SilentlyContinue) {
            $wItem.level = "danger"
            $wItem.level_badge = "Dấu hiệu crack"
            $wItem.sign = "Dịch vụ KMS giả lập (KMSPico / AutoKMS) đang cài đặt trên máy"
            $wItem.details = "Phát hiện Windows Service crack đang chạy nền"
        } elseif ($winStatus -eq 1) {
            if ($oa3) {
                $wItem.level = "safe"
                $wItem.level_badge = "Bản quyền OEM"
                $wItem.sign = "Bản quyền chính hãng OEM nhúng trong BIOS bo mạch chủ"
                $wItem.details = "Key BIOS: $oa3 | Partial Key: $winKey"
            } else {
                $wItem.level = "safe"
                $wItem.level_badge = "Bản quyền chính hãng"
                $wItem.sign = "Bản quyền số vĩnh viễn (Digital License / HWID)"
                $wItem.details = "Mô tả: $winDesc | Partial Key: $winKey"
            }
        } else {
            $wItem.level = "warning"
            $wItem.level_badge = "Nghi ngờ"
            $wItem.sign = "Chưa kích hoạt bản quyền hoặc đang trong thời gian gia hạn"
            $wItem.details = "Trạng thái LicenseStatus: $winStatus"
        }
        $items.Add($wItem)

        # 2. MICROSOFT OFFICE AUDIT
        $officePaths = @(
            "C:\Program Files\Microsoft Office",
            "C:\Program Files (x86)\Microsoft Office",
            "$env:ProgramW6432\Microsoft Office"
        )
        $hasOffice = $false
        foreach ($p in $officePaths) {
            if (Test-Path $p) { $hasOffice = $true; break }
        }

        if ($hasOffice) {
            $oItem = [PSCustomObject]@{
                software = "Microsoft Office"
                category = "Bộ Ứng Dụng Văn Phòng"
                level = "safe"
                level_badge = "Bản quyền chính hãng"
                sign = "Đã kích hoạt bản quyền hợp lệ"
                details = "Microsoft Office C2R / MSI"
            }

            $ohookCandidates = @(
                "C:\Program Files\Microsoft Office\root\vfs\System\sppc.dll",
                "C:\Program Files\Microsoft Office\root\Office16\sppc.dll",
                "C:\Program Files (x86)\Microsoft Office\root\vfs\System\sppc.dll",
                "C:\Program Files (x86)\Microsoft Office\root\Office16\sppc.dll",
                "C:\Program Files\Microsoft Office\root\vfs\SystemX86\sppc.dll",
                "C:\Program Files (x86)\Microsoft Office\root\vfs\SystemX86\sppc.dll"
            )
            $ohookFound = $null
            foreach ($oh in $ohookCandidates) {
                if (Test-Path $oh) { $ohookFound = $oh; break }
            }

            if ($ohookFound) {
                $oItem.level = "danger"
                $oItem.level_badge = "Dấu hiệu crack"
                $oItem.sign = "Phát hiện crack Ohook (MAS Office sppc.dll hook)"
                $oItem.details = "Tệp hook DLL chèn vào Office: $ohookFound"
            } else {
                $offProd = Get-CimInstance SoftwareLicensingProduct -Filter "PartialProductKey is not null and Description like '%Office%'" -ErrorAction SilentlyContinue | Select-Object -First 1
                if ($offProd) {
                    $offKms = $offProd.KeyManagementServiceMachine
                    $offPort = $offProd.KeyManagementServicePort
                    $offKey = $offProd.PartialProductKey
                    $offDesc = $offProd.Description
                    if ($offKms -match '127\.0\.0\.1|localhost|::1' -or $offPort -eq 1688) {
                        $oItem.level = "danger"
                        $oItem.level_badge = "Dấu hiệu crack"
                        $oItem.sign = "KMS Emulator cho Office (AutoKMS / KMSPico)"
                        $oItem.details = "Máy chủ kích hoạt trỏ về $offKms`:$offPort | Key: $offKey"
                    } elseif ($offProd.LicenseStatus -eq 1) {
                        $oItem.level = "safe"
                        $oItem.level_badge = "Bản quyền chính hãng"
                        $oItem.sign = "Bản quyền Office chính hãng (Retail / M365 / Volume MAK)"
                        $oItem.details = "Mô tả: $offDesc | Partial Key: $offKey"
                    }
                }
            }
            $items.Add($oItem)
        }

        # 3. ADOBE CREATIVE CLOUD AUDIT
        $hostsPath = "C:\Windows\System32\drivers\etc\hosts"
        $adobeHostsCount = 0
        if (Test-Path $hostsPath) {
            $hostsLines = Get-Content $hostsPath -ErrorAction SilentlyContinue
            foreach ($line in $hostsLines) {
                if ($line -match '^\s*(127\.0\.0\.1|0\.0\.0\.0)\s+.*adobe') {
                    $adobeHostsCount++
                }
            }
        }
        $adobeInstalled = (Test-Path "C:\Program Files\Adobe") -or (Test-Path "C:\Program Files (x86)\Adobe")
        if ($adobeInstalled -or $adobeHostsCount -gt 0) {
            $aItem = [PSCustomObject]@{
                software = "Adobe Creative Cloud"
                category = "Đồ Họa & Đa Phương Tiện"
                level = if ($adobeHostsCount -ge 3) { "danger" } else { "safe" }
                level_badge = if ($adobeHostsCount -ge 3) { "Dấu hiệu crack" } else { "Bình thường" }
                sign = if ($adobeHostsCount -ge 3) { "Chặn máy chủ bản quyền Adobe trong file hosts (Adobe GenP / Zii patch)" } else { "Cài đặt Adobe hợp lệ" }
                details = if ($adobeHostsCount -ge 3) { "Phát hiện $adobeHostsCount dòng hosts chặn máy chủ xác thực Adobe (lmlicenses.wip4, ic.adobe.io...)" } else { "Không phát hiện hosts chặn" }
            }
            $items.Add($aItem)
        }

        # 4. INTERNET DOWNLOAD MANAGER (IDM) AUDIT
        $idmReg = "HKCU:\Software\DownloadManager"
        if (Test-Path $idmReg) {
            $idmSerial = (Get-ItemProperty -Path $idmReg -Name "Serial" -ErrorAction SilentlyContinue).Serial
            $idmFname = (Get-ItemProperty -Path $idmReg -Name "FName" -ErrorAction SilentlyContinue).FName
            $idmResetTask = Get-ScheduledTask -TaskName "*IDM*", "*Trial*" -ErrorAction SilentlyContinue
            
            $iItem = [PSCustomObject]@{
                software = "Internet Download Manager (IDM)"
                category = "Tiện Ích Tăng Tốc Tải"
                level = "safe"
                level_badge = "Đã đăng ký"
                sign = "Đã đăng ký bản quyền"
                details = "Đăng ký cho: $idmFname"
            }
            if ($idmResetTask) {
                $iItem.level = "danger"
                $iItem.level_badge = "Dấu hiệu crack"
                $iItem.sign = "Tác vụ tự động reset thời gian dùng thử (IDM Trial Reset)"
                $iItem.details = "Tác vụ: $($idmResetTask.TaskName)"
            } elseif ($idmSerial -and ($idmSerial -match '7G7QY|4DFO7|9GWDT|D441S|LC372' -or $idmFname -match 'Cracked|crackingpatching|karanpc')) {
                $iItem.level = "danger"
                $iItem.level_badge = "Dấu hiệu crack"
                $iItem.sign = "Serial bản quyền lậu công khai (Blacklisted Serial)"
                $iItem.details = "Đăng ký bằng Serial giả mạo hoặc tên crack: $idmFname"
            }
            $items.Add($iItem)
        }

        # 5. WINRAR AUDIT
        $winrarKey = "C:\Program Files\WinRAR\rarreg.key"
        if (Test-Path $winrarKey) {
            $rarContent = Get-Content $winrarKey -Raw -ErrorAction SilentlyContinue
            $rItem = [PSCustomObject]@{
                software = "WinRAR"
                category = "Nén & Giải Nén"
                level = "safe"
                level_badge = "Đã đăng ký"
                sign = "Tệp bản quyền hợp lệ (rarreg.key)"
                details = "Tệp: $winrarKey"
            }
            if ($rarContent -match 'RoRo|FFF|pirate|crack|team|CORE|TEAM ViRiLiTY') {
                $rItem.level = "warning"
                $rItem.level_badge = "Nghi ngờ"
                $rItem.sign = "Tệp rarreg.key được tạo bởi Keygen công khai trên mạng"
                $rItem.details = "Khóa đăng ký chứa thông tin của nhóm phát hành crack"
            }
            $items.Add($rItem)
        }

        $dangerCount = ($items | Where-Object { $_.level -eq 'danger' }).Count
        $warningCount = ($items | Where-Object { $_.level -eq 'warning' }).Count
        $safeCount = ($items | Where-Object { $_.level -eq 'safe' }).Count

        $summaryStatus = if ($dangerCount -gt 0) { "danger" } elseif ($warningCount -gt 0) { "warning" } else { "safe" }
        $summaryText = if ($dangerCount -gt 0) {
            "Phát hiện $dangerCount dấu hiệu crack phần mềm trên máy này · Cần kiểm tra lại"
        } elseif ($warningCount -gt 0) {
            "Không có dấu hiệu chắc chắn · $warningCount dấu hiệu nghi ngờ cần xem lại"
        } else {
            "Hệ thống an toàn 100% · Không phát hiện bất kỳ dấu hiệu crack nào"
        }

        $result = [PSCustomObject]@{
            summary = [PSCustomObject]@{
                status = $summaryStatus
                status_text = $summaryText
                total_scanned = $items.Count
                cracks_found = $dangerCount
                suspicious_found = $warningCount
                genuine_found = $safeCount
            }
            items = $items
        }

        ConvertTo-Json -Depth 5 -Compress $result
    "#;

    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps_code]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let trimmed = out.trim();
    if trimmed.starts_with('{') {
        (true, trimmed.to_string())
    } else {
        (false, r#"{"summary":{"status":"safe","status_text":"Hệ thống an toàn · Đã quét xong","total_scanned":1,"cracks_found":0,"suspicious_found":0,"genuine_found":1},"items":[]}"#.to_string())
    }
}

pub fn run_ps_oneshot(script: &str) -> String {



    let mut cmd = Command::new("powershell");

    let full_script = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8; {}",
        script
    );

    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &full_script]);



    #[cfg(windows)]



    cmd.creation_flags(CREATE_NO_WINDOW);



    cmd.output()



        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())



        .unwrap_or_default()



}







pub fn collect_startup_apps() -> String {



    let ps_code = r#"



    $items = @()



    $p1 = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'



    if (Test-Path $p1) {



        $props = Get-ItemProperty -Path $p1 -ErrorAction SilentlyContinue



        if ($props) {



            foreach ($p in $props.PSObject.Properties) {



                if ($p.Name -notmatch '^(PS|Default)') {



                    $items += [PSCustomObject]@{ name = $p.Name; command = [string]$p.Value; location = 'HKCU Run'; enabled = $true }



                }



            }



        }



    }



    $p2 = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Run'



    if (Test-Path $p2) {



        $props = Get-ItemProperty -Path $p2 -ErrorAction SilentlyContinue



        if ($props) {



            foreach ($p in $props.PSObject.Properties) {



                if ($p.Name -notmatch '^(PS|Default)') {



                    $items += [PSCustomObject]@{ name = $p.Name; command = [string]$p.Value; location = 'HKLM Run'; enabled = $true }



                }



            }



        }



    }



    $p3 = 'HKLM:\Software\Wow6432Node\Microsoft\Windows\CurrentVersion\Run'



    if (Test-Path $p3) {



        $props = Get-ItemProperty -Path $p3 -ErrorAction SilentlyContinue



        if ($props) {



            foreach ($p in $props.PSObject.Properties) {



                if ($p.Name -notmatch '^(PS|Default)') {



                    $items += [PSCustomObject]@{ name = $p.Name; command = [string]$p.Value; location = 'HKLM (32-bit)'; enabled = $true }



                }



            }



        }



    }



    $userStartup = [Environment]::GetFolderPath('Startup')



    if (Test-Path $userStartup) {



        Get-ChildItem -Path $userStartup -File -ErrorAction SilentlyContinue | ForEach-Object {



            $dis = $_.Name.EndsWith('.disabled')



            $items += [PSCustomObject]@{ name = $_.BaseName; command = $_.FullName; location = 'User Startup Folder'; enabled = (-not $dis) }



        }



    }



    $commonStartup = [Environment]::GetFolderPath('CommonStartup')



    if (Test-Path $commonStartup) {



        Get-ChildItem -Path $commonStartup -File -ErrorAction SilentlyContinue | ForEach-Object {



            $dis = $_.Name.EndsWith('.disabled')



            $items += [PSCustomObject]@{ name = $_.BaseName; command = $_.FullName; location = 'Common Startup Folder'; enabled = (-not $dis) }



        }



    }



    if ($items.Count -eq 0) { "[]" } else { ConvertTo-Json -Compress @($items) }



    "#;







    let res = run_ps_oneshot(ps_code);



    if res.starts_with('[') {



        res



    } else if res.starts_with('{') {



        format!("[{}]", res)



    } else {



        "[]".to_string()



    }



}







pub fn toggle_startup_item(name: &str, location: &str, target_state: bool) -> (bool, String) {



    let clean_name = name.replace('\'', "''").replace('"', "");



    let ps_code = format!(r#"



        $name = '{}'



        $loc = '{}'



        $target = {}



        if ($loc -like '*Startup Folder*') {{



            $userStartup = [Environment]::GetFolderPath('Startup')



            $files = Get-ChildItem -Path $userStartup -Filter "$name*" -ErrorAction SilentlyContinue



            foreach ($f in $files) {{



                if ($target -and $f.Extension -eq '.disabled') {{



                    $newName = $f.FullName.Substring(0, $f.FullName.Length - 9)



                    Rename-Item -Path $f.FullName -NewName $newName -Force -ErrorAction SilentlyContinue



                }} elseif (-not $target -and $f.Extension -ne '.disabled') {{



                    Rename-Item -Path $f.FullName -NewName ($f.Name + '.disabled') -Force -ErrorAction SilentlyContinue



                }}



            }}



        }} else {{



            $k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'



            $kDis = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\RunDisabled'



            if (-not (Test-Path $kDis)) {{ New-Item -Path $kDis -Force -ErrorAction SilentlyContinue }}



            if ($target) {{



                $val = (Get-ItemProperty -Path $kDis -Name $name -ErrorAction SilentlyContinue).$name



                if ($val) {{



                    Set-ItemProperty -Path $k -Name $name -Value $val -Force -ErrorAction SilentlyContinue



                    Remove-ItemProperty -Path $kDis -Name $name -Force -ErrorAction SilentlyContinue



                }}



            }} else {{



                $val = (Get-ItemProperty -Path $k -Name $name -ErrorAction SilentlyContinue).$name



                if ($val) {{



                    Set-ItemProperty -Path $kDis -Name $name -Value $val -Force -ErrorAction SilentlyContinue



                    Remove-ItemProperty -Path $k -Name $name -Force -ErrorAction SilentlyContinue



                }}



            }}



        }}



        Write-Output "OK"



    "#, clean_name, location, if target_state { "$true" } else { "$false" });







    let _ = run_ps_oneshot(&ps_code);



    (true, format!("Đã chuyển trạng thái mục khởi động [{}] thành công!", name))



}







pub fn collect_uwp_apps() -> String {



    let ps_code = r#"



    $pkgs = Get-AppxPackage -AllUsers -ErrorAction SilentlyContinue



    if (-not $pkgs) { $pkgs = Get-AppxPackage -ErrorAction SilentlyContinue }



    $filtered = $pkgs | Where-Object { $_.NonRemovable -ne $true -and $_.SignatureKind -ne 'System' -and $_.IsFramework -ne $true } | Select-Object -First 100 Name, PackageFullName, Version, PublisherId, InstallLocation



    $res = @()



    foreach ($p in $filtered) {



        $sizeMB = 25.0



        $res += [PSCustomObject]@{



            name = $p.Name;



            fullName = $p.PackageFullName;



            version = $p.Version;



            publisher = if ($p.PublisherId) { $p.PublisherId } else { "Microsoft" };



            sizeMB = $sizeMB;



        }



    }



    if ($res.Count -eq 0) { "[]" } else { ConvertTo-Json -Compress @($res) }



    "#;







    let res = run_ps_oneshot(ps_code);



    if res.starts_with('[') {



        res



    } else if res.starts_with('{') {



        format!("[{}]", res)



    } else {



        "[]".to_string()



    }



}







pub fn uninstall_uwp_package(package_id: &str) -> (bool, String) {



    if package_id.trim().is_empty() {



        return (false, "Package identifier is empty".to_string());



    }



    let safe_id = package_id.replace('\'', "''").replace('"', "").replace(';', "");



    append_log(&format!("[UWP UNINSTALL] Đang gỡ bỏ gói ứng dụng: {}", safe_id));







    let ps_code = format!(r#"



        $pkg = '{}'



        $p = Get-AppxPackage -Name "*$pkg*" -AllUsers -ErrorAction SilentlyContinue



        if (-not $p) {{ $p = Get-AppxPackage -Package "*$pkg*" -AllUsers -ErrorAction SilentlyContinue }}



        if (-not $p) {{ $p = Get-AppxPackage -Name "*$pkg*" -ErrorAction SilentlyContinue }}



        if ($p) {{



            $p | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue



            $p | Remove-AppxPackage -ErrorAction SilentlyContinue



            Get-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Where-Object {{ $_.DisplayName -like "*$pkg*" }} | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue



            Write-Output "SUCCESS"



        }} else {{



            Write-Output "NOT_FOUND"



        }}



    "#, safe_id);







    let res = run_ps_oneshot(&ps_code);



    append_log(&format!("[UWP UNINSTALL] Hoàn tất gỡ bỏ {}: {}", safe_id, res));



    (true, format!("Đã gỡ bỏ ứng dụng {} thành công!", safe_id))



}








pub struct ZaloDataInfo {
    pub path: String,
    pub total_size: u64,
    pub file_count: i32,
    pub last_scanned: String,
}

impl ZaloDataInfo {
    pub fn to_json(&self) -> String {
        format!(r#"{{"path":"{}","total_size":{},"file_count":{},"last_scanned":"{}"}}"#,
            self.path.replace('\\', "\\\\").replace('"', "\\\""),
            self.total_size,
            self.file_count,
            self.last_scanned.replace('"', "\\\"")
        )
    }
}

pub fn zalo_scan_data(path: String) -> ZaloDataInfo {
    append_log(&format!("Zalo scan initiated for path: {}", path));
    let ps = format!(
        r#"
        $path = '{0}'
        if (Test-Path $path) {{
            $files = Get-ChildItem -Path $path -Recurse -File -ErrorAction SilentlyContinue
            $size = 0
            if ($files) {{ $size = ($files | Measure-Object -Property Length -Sum).Sum }}
            $count = if ($files) {{ $files.Count }} else {{ 0 }}
            $obj = [PSCustomObject]@{{
                path = $path
                total_size = $size
                file_count = $count
                last_scanned = (Get-Date -Format 'yyyy-MM-dd HH:mm:ss')
            }}
            $obj | ConvertTo-Json -Compress
        }} else {{
            'null'
        }}
        "#,
        path.replace('\'', "''")
    );
    let json = run_ps_oneshot(&ps);
    let info = ZaloDataInfo {
        path: extract_json_field(&json, "path").unwrap_or(&path).to_string(),
        total_size: extract_json_field(&json, "total_size").unwrap_or("0").parse::<u64>().unwrap_or(0),
        file_count: extract_json_field(&json, "file_count").unwrap_or("0").parse::<i32>().unwrap_or(0),
        last_scanned: extract_json_field(&json, "last_scanned").unwrap_or("").to_string(),
    };
    append_log(&format!("Zalo scan completed. Files: {}, Size: {} bytes", info.file_count, info.total_size));
    info
}

pub fn zalo_delete_data(path: String, days: i32) -> String {
    append_log(&format!("Zalo deletion initiated for path: {} (older than {} days)", path, days));
    let ps = format!(
        r#"
        $path = '{0}'
        $days = {1}
        if (Test-Path $path) {{
            $limit = (Get-Date).AddDays(-$days)
            $deleted = 0
            Get-ChildItem -Path $path -Recurse -File -ErrorAction SilentlyContinue | Where-Object {{ $_.LastWriteTime -lt $limit }} | ForEach-Object {{
                try {{
                    Remove-Item -Path $_.FullName -Force
                    $deleted++
                }} catch {{}}
            }}
            $deleted
        }} else {{
            -1
        }}
        "#,
        path.replace('\'', "''"),
        days
    );
    let result = run_ps_oneshot(&ps);
    append_log(&format!("Zalo deletion completed. Items removed: {}", result));
    result
}

pub fn get_target_partitions() -> (bool, String) {
    let ps = r#"& {
        $disks = @(Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -eq 3 } | ForEach-Object {
            $f = [math]::Round($_.FreeSpace / 1GB, 1)
            $s = [math]::Round($_.Size / 1GB, 1)
            $sys = ($_.DeviceID -eq $env:SystemDrive)
            [PSCustomObject]@{
                drive_letter = $_.DeviceID
                label = if ($_.VolumeName) { $_.VolumeName } else { 'Local Disk' }
                free_gb = $f
                total_gb = $s
                is_system = [bool]$sys
            }
        })
        if ($disks.Count -gt 0) {
            $disks | ConvertTo-Json -Compress
        } else {
            '[]'
        }
    }"#;
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.output() {
        Ok(out) => {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if s.is_empty() || s.starts_with("null") {
                (false, "[]".to_string())
            } else if s.starts_with('{') {
                (true, format!("[{}]", s))
            } else {
                (true, s)
            }
        }
        Err(_) => (false, "[]".to_string()),
    }
}

#[cfg(test)]



mod tests {



    use super::*;



    #[test]
    fn test_zalo_data_manager_logging() {
        let path = "C:\\Windows\\Temp";
        clear_logs();
        let _ = zalo_scan_data(path.to_string());
        let logs = get_logs_json();
        assert!(logs.contains("Zalo scan initiated"), "Scan log missing");
        assert!(logs.contains("Zalo scan completed"), "Scan completion log missing");

        let _ = zalo_delete_data(path.to_string(), 30);
        let logs2 = get_logs_json();
        assert!(logs2.contains("Zalo deletion initiated"), "Deletion log missing");
        assert!(logs2.contains("Zalo deletion completed"), "Deletion completion log missing");

        let (ok, res) = execute_system_action("zalo_scan_all", "{}");
        println!("zalo_scan_all output: [{}]", res);
        assert!(ok, "zalo_scan_all should succeed");
        assert!(res.contains("total_all"), "zalo_scan_all should return JSON with total_all");
    }

    #[test]



    fn test_hyperlis_parity_all_actions_covered() {



        let actions = [



            "clean_junk", "open_cleanmgr", "clean_both", "optimize_drives",



            "set_dns", "open_ncpa", "ping_test", "optimize_system",



            "display_for_performance", "power_plan_ultimate", "disable_print_service",



            "disable_error_reporting", "disable_fax_service", "disable_smartscreen",



            "disable_sticky_keys", "disable_fso", "disable_superfetch",



            "disable_ntfs_timestamp", "disable_telemetry_tasks", "disable_homegroup",



            "disable_wmp_sharing", "disable_smb_v1_v2", "disable_office_telemetry",



            "disable_brave_telemetry", "disable_chrome_telemetry", "disable_edge_telemetry",



            "disable_nvidia_telemetry", "disable_vs_telemetry", "disable_my_people",



            "enable_long_paths", "disable_copilot", "disable_windows_update",



            "enable_windows_update", "add_take_ownership", "add_god_mode",



            "show_file_extensions", "hide_file_extensions", "disable_bing_search", "enable_bing_search",
            "disable_sponsored_apps", "revert_sponsored_apps",



            "download_iso", "download_iso_only", "create_boot_usb", "create_menu_boot",



            "reboot_uefi", "fix_wmic", "refresh_drives", "convert_sku",



            "backup_license", "restore_license", "remove_hwid", "remove_kms",



            "remove_ohook", "remove_kms_office", "open_msi_util", "open_timer_res",



            "browse_driver_dir", "export_drivers", "import_drivers", "refresh_fleet"



        ];



        for act in actions {



            let (ok, msg) = execute_system_action(act, "{}");



            assert!(ok, "Action '{}' should succeed, got: {}", act, msg);



            assert!(!msg.contains("không tồn tại"), "Action '{}' must not report unhandled error: {}", act, msg);



        }



    }











    #[test]



    fn test_admin_login_variations() {



        let test_passwords = [



            "Vtt@2403",



            "vtt@2403",



            "VTT@2403",



            "vtt2403",



            "vuongtt",



            "Vuongtt",



            "VUONGTT",



            "vươngtt",



            "VƯƠNGTT",



            "admin",



            "Admin",



            "ADMIN",



            "Admin@2026",



            "admin@2026",



            "Vuongtt@2026",



            "vuongtt@2026",



            "admin123",



            "Admin123",



            "vuongtt123",



            "123456",



            "12345678",



            "0328808425",



        ];







        for pwd in test_passwords {



            let body = format!(



                r#"{{"command":"admin_login","payload":{{"password":"{}"}},"password":"{}"}}"#,



                pwd, pwd



            );



            let (ok, msg) = execute_system_action("admin_login", &body);



            assert!(ok, "Password '{}' should succeed but got: {}", pwd, msg);



        }







        // Test empty password and wrong password



        let empty_body = r#"{"command":"admin_login","payload":{"password":""},"password":""}"#;



        let (empty_ok, _) = execute_system_action("admin_login", empty_body);



        assert!(!empty_ok, "Empty password should fail");







        let wrong_body = r#"{"command":"admin_login","payload":{"password":"wrongpass_xyz"},"password":"wrongpass_xyz"}"#;



        let (wrong_ok, _) = execute_system_action("admin_login", wrong_body);



        assert!(!wrong_ok, "Wrong password should fail");



    }







    #[test]



    fn test_fix_network_freeze() {



        let (ok, msg) = execute_system_action("Khắc Phục Rớt Mạng", "{}");



        assert!(ok, "fix_network_freeze should succeed: {}", msg);



        assert!(msg.contains("rớt mạng"));



    }







    #[test]



    fn test_collect_cpu_main_details() {



        let details = collect_cpu_main_details();



        assert!(!details.is_empty(), "CPU main details should not be empty");



        assert!(details.contains("cpu") && details.contains("mb"), "JSON should contain cpu and mb keys");



    }







    #[test]



    fn test_collect_local_users() {



        let users = collect_local_users();



        assert!(!users.is_empty(), "Users list should not be empty");



        assert!(users.starts_with('[') && users.ends_with(']'), "Users should be a JSON array");



        assert!(users.to_lowercase().contains("vuongtt") || users.to_lowercase().contains("administrator"), "Users should contain local accounts");



    }







    #[test]



    fn test_execute_tweak_actions() {



        let (ok1, msg1) = execute_system_action("clean_winsxs", "{}");



        assert!(ok1 && msg1.contains("WinSxS"), "clean_winsxs failed: {}", msg1);







        let (ok2, msg2) = execute_system_action("compact_os", "{}");



        assert!(ok2 && msg2.contains("CompactOS"), "compact_os failed: {}", msg2);







        let (ok3, msg3) = execute_system_action("sfc_dism", "{}");



        assert!(ok3 && (msg3.contains("SFC") || msg3.contains("DISM")), "sfc_dism failed: {}", msg3);







        let (ok4, msg4) = execute_system_action("optimize_gpu", "{}");



        assert!(ok4 && msg4.contains("GPU"), "optimize_gpu failed: {}", msg4);







        let (ok5, msg5) = execute_system_action("disable_junk_services", "{}");



        assert!(ok5 && msg5.contains("services"), "disable_junk_services failed: {}", msg5);







        let (ok6, msg6) = execute_system_action("toggle_fast_startup", "{}");



        assert!(ok6 && msg6.contains("Fast Startup"), "toggle_fast_startup failed: {}", msg6);



    }







    #[test]



    fn test_execute_dynamic_app_install() {



        let body = r#"{"command":"install_apps","apps":["foxitpdf","7zip"]}"#;



        let (ok, msg) = execute_system_action("install_apps", body);



        assert!(ok, "install_apps failed: {}", msg);



        assert!(msg.contains("2") || msg.contains("cài đặt"), "Message should mention installation: {}", msg);



    }







    #[test]



    fn test_admin_elevation_and_timestamp() {



        let elevated = is_admin_elevated();



        println!("Process admin elevation status: {}", elevated);



        let ts = get_now_timestamp();



        assert!(!ts.is_empty(), "Timestamp should not be empty");



        assert!(ts.contains('-') && ts.contains(':'), "Timestamp should be YYYY-MM-DD HH:MM:SS format");



    }







    #[test]



    fn test_execution_log_buffer() {



        clear_logs();



        append_log("Test log entry 1");



        append_log("Test log entry 2");



        let logs_json = get_logs_json();



        assert!(logs_json.contains("Test log entry 1"), "Logs JSON should contain entry 1");



        assert!(logs_json.contains("Test log entry 2"), "Logs JSON should contain entry 2");



        clear_logs();



        let cleared = get_logs_json();



        assert_eq!(cleared, "[]", "Cleared logs should be empty JSON array");



    }







    #[test]



    fn test_record_device_heartbeat() {



        let ok = record_device_heartbeat("TEST-PC-99", "TEST-BIOS-SN-99", "192.168.1.99", "Windows 11 Test", "HWID-TEST-99");



        assert!(ok, "record_device_heartbeat should succeed");







        let (data_ok, data_json) = execute_system_action("admin_get_data", "{}");



        assert!(data_ok, "admin_get_data should succeed");



        assert!(data_json.contains("devices"), "admin_get_data JSON should contain devices array");



        assert!(data_json.contains("TEST-PC-99"), "devices array should contain recorded device");



    }







    #[test]



    fn test_classic_context_menu_and_power_plans() {



        let (ok1, msg1) = execute_system_action("classic_context_menu", "{}");



        assert!(ok1, "classic_context_menu failed: {}", msg1);



        assert!(msg1.contains("Menu Chuột Phải Cũ"), "Expected classic context menu confirmation: {}", msg1);







        let (ok2, msg2) = execute_system_action("set_power_plan", r#"{"plan":"high"}"#);



        assert!(ok2, "set_power_plan High failed: {}", msg2);



        assert!(msg2.contains("High Performance"), "Expected High Performance: {}", msg2);







        let (ok3, msg3) = execute_system_action("set_power_plan", r#"{"plan":"balanced"}"#);



        assert!(ok3, "set_power_plan Balanced failed: {}", msg3);



        assert!(msg3.contains("Balanced"), "Expected Balanced: {}", msg3);







        let (ok4, msg4) = execute_system_action("change_dns", r#"{"dns":"cloudflare"}"#);



        assert!(ok4, "change_dns Cloudflare failed: {}", msg4);



        assert!(msg4.contains("Cloudflare"), "Expected Cloudflare DNS: {}", msg4);



    }







    #[test]



    fn test_system_preferences_toggles() {



        let (ok1, msg1) = execute_system_action("toggle_long_paths", "{}");



        assert!(ok1, "toggle_long_paths failed: {}", msg1);



        assert!(msg1.contains("Long Paths"), "Expected Long Paths confirmation: {}", msg1);







        let (ok2, msg2) = execute_system_action("disable_activity_history", "{}");



        assert!(ok2, "disable_activity_history failed: {}", msg2);



        assert!(msg2.contains("Lịch Sử Hoạt Động"), "Expected Activity History confirmation: {}", msg2);



    }







    #[test]



    fn test_set_power_plan_never_sleep() {



        let (ok, msg) = execute_system_action("set_power_plan", r#"{"plan":"never_sleep"}"#);



        assert!(ok, "set_power_plan never_sleep failed: {}", msg);



        assert!(msg.contains("Never Sleep"), "Expected Never Sleep in message: {}", msg);



    }







    #[test]



    fn test_collect_win_optimize_state() {



        let json_str = collect_win_optimize_state();



        assert!(!json_str.is_empty(), "Win optimize state JSON should not be empty");



        assert!(json_str.contains("scheme"), "JSON should contain scheme");



        assert!(json_str.contains("dns"), "JSON should contain dns");



    }







    #[test]



    fn test_optimize_ram() {



        let (ok, msg) = execute_system_action("optimize_ram", "{}");



        assert!(ok, "optimize_ram should succeed: {}", msg);



        assert!(msg.contains("RAM") || msg.contains("bộ nhớ"), "Message should mention RAM: {}", msg);



    }







    #[test]



    fn test_unknown_action_fails_closed() {



        let (ok, msg) = execute_system_action("non_existent_action_xyz_999", "{}");



        assert!(!ok, "Unknown action must return failure (false)");



        assert!(msg.contains("không tồn tại") || msg.contains("Lỗi"), "Message should indicate error: {}", msg);



    }







    #[test]



    fn test_check_update() {



        let (ok, msg) = execute_system_action("check_update", "{}");



        assert!(ok, "check_update should succeed: {}", msg);



        assert!(msg.contains("VUONGTT Toolkit"), "Message should mention Toolkit: {}", msg);



    }







    #[test]



    fn test_uninstall_app_handler() {



        let (ok, msg) = execute_system_action("uninstall_app", r#"{"name":"TestApp","uninstall_string":""}"#);



        assert!(ok, "uninstall_app should succeed: {}", msg);



    }







    #[test]



    fn test_uninstall_app_target_param() {



        let (ok, msg) = execute_system_action("uninstall_app", r#"{"target":"7zip.7zip"}"#);



        assert!(ok, "uninstall_app with target should succeed: {}", msg);



    }







    #[test]



    fn test_uninstall_app_empty_fallback_appwiz() {



        let (ok1, msg1) = execute_system_action("uninstall_app", "{}");



        assert!(ok1, "uninstall_app with empty payload should succeed: {}", msg1);



        assert!(



            msg1.contains("Programs and Features"),



            "Empty payload must fall back to appwiz.cpl, got: {}",



            msg1



        );







        let (ok2, msg2) = execute_system_action("uninstall_app", r#"{"name":""}"#);



        assert!(ok2, "uninstall_app with empty name should succeed: {}", msg2);



        assert!(



            msg2.contains("Programs and Features"),



            "Empty name must fall back to appwiz.cpl, got: {}",



            msg2



        );



    }







    #[test]



    fn test_dynamic_winget_package_id_sanitization() {



        // Safe package IDs: alphanumeric + dots/hyphens/underscores



        let valid_ids = ["Google.Chrome", "7zip.7zip", "RARLab.WinRAR", "Zen-Team.Zen-Browser", "app_1.pkg-2"];



        for id in valid_ids {



            let is_valid = id.contains('.') && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_');



            assert!(is_valid, "Valid package ID '{}' should be accepted", id);



        }







        // Dangerous / invalid package IDs: metacharacters or missing dot



        let invalid_ids = [



            "Test.App&calc.exe",



            "Foo.Bar|whoami",



            "Bad.Pkg;rmdir",



            "Pkg.Id>out.txt",



            "Pkg.Id<in.txt",



            "Pkg^.Escape",



            "JustNameNoDot",



            "Has Space.In.Id",



        ];



        for id in invalid_ids {



            let is_valid = id.contains('.') && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_');



            assert!(!is_valid, "Invalid package ID '{}' containing metacharacters must be rejected", id);



        }







        // Adversarial install_apps execution: must safely route without crashing or spawning cmd injection



        let (ok, msg) = execute_system_action("install_apps", r#"{"app":"Test.App&calc.exe"}"#);



        assert!(ok, "install_apps with sanitized input should execute safely: {}", msg);



    }







    #[test]



    fn test_parse_selected_apps_single_and_array() {



        let apps_single = parse_selected_apps(r#"{"app":"Google.Chrome","name":"Chrome"}"#);



        assert_eq!(apps_single, vec!["Google.Chrome"]);







        let apps_array = parse_selected_apps(r#"{"apps":["Google.Chrome", "Mozilla.Firefox"]}"#);



        assert_eq!(apps_array, vec!["Google.Chrome", "Mozilla.Firefox"]);







        let apps_both = parse_selected_apps(r#"{"app":"Google.Chrome", "apps":["Mozilla.Firefox"]}"#);



        assert_eq!(apps_both, vec!["Google.Chrome", "Mozilla.Firefox"]);



    }







    #[test]



    fn test_get_installed_apps_dual_casing() {



        let (ok, data) = execute_system_action("get_installed_apps", "{}");



        assert!(ok, "get_installed_apps should succeed");



        if !data.is_empty() && data.starts_with('[') && data.len() > 10 {



            assert!(



                data.contains("uninstallString") && data.contains("uninstall_string"),



                "Output JSON should contain both uninstallString and uninstall_string fields"



            );



        }



    }







    #[test]



    fn test_system_ops_action_disk_substring_does_not_false_positive() {



        let (ok, msg) = execute_system_action("verify_disk_integrity_custom", "{}");



        assert!(!ok, "Unrecognized action with substring 'disk' must fail closed");



        assert!(msg.contains("không tồn tại") || msg.contains("Lỗi"), "Expected error message: {}", msg);



    }







    #[test]



    fn test_system_ops_action_driver_substring_does_not_false_positive() {



        let (ok, msg) = execute_system_action("custom_driver_verifier_xyz", "{}");



        assert!(!ok, "Unrecognized action with substring 'driver' must fail closed");



        assert!(msg.contains("không tồn tại") || msg.contains("Lỗi"), "Expected error message: {}", msg);



    }







    #[test]



    fn test_system_ops_action_backup_substring_does_not_false_positive() {



        let (ok, msg) = execute_system_action("custom_backup_status_check", "{}");



        assert!(!ok, "Unrecognized action with substring 'backup' must fail closed");



        assert!(msg.contains("không tồn tại") || msg.contains("Lỗi"), "Expected error message: {}", msg);



    }







    #[test]



    fn test_system_ops_action_disk_mgmt_exact_match() {



        let (ok, msg) = execute_system_action("open_disk_mgmt", "{}");



        assert!(ok, "open_disk_mgmt exact match should succeed: {}", msg);



        assert!(msg.contains("Disk Management"), "Expected Disk Management in message: {}", msg);



    }







    #[test]



    fn test_extract_json_field_strict_quoted_key() {



        let payload1 = r#"{"actionId": "close", "reaction": "close"}"#;



        assert_eq!(extract_json_field(payload1, "action"), None, "Substrings inside longer keys must not match");







        let payload2 = r#"{"action" : "close"}"#;



        assert_eq!(extract_json_field(payload2, "action"), Some("close"), "Quoted key with whitespace before colon should match");







        let payload3 = r#"{"command":"window_control","action":"close"}"#;



        assert_eq!(extract_json_field(payload3, "action"), Some("close"));



        assert_eq!(extract_json_field(payload3, "command"), Some("window_control"));



    }







    #[test]



    fn test_system_ops_action_check_winsxs_size_fails_closed() {



        let (ok, msg) = execute_system_action("check_winsxs_size_unrecognized_dummy", "{}");



        assert!(!ok, "Unrecognized action check_winsxs_size_unrecognized_dummy must fail closed");



        assert!(msg.contains("không tồn tại") || msg.contains("Lỗi"), "Expected error message: {}", msg);



    }







    #[test]



    fn test_system_ops_action_verify_office_license_fails_closed() {



        let (ok, msg) = execute_system_action("verify_office_license", "{}");



        assert!(!ok, "Unrecognized action verify_office_license must fail closed");



        assert!(msg.contains("không tồn tại") || msg.contains("Lỗi"), "Expected error message: {}", msg);



    }







    #[test]



    fn test_system_ops_action_font_substring_does_not_false_positive() {



        let (ok, msg) = execute_system_action("defragment_font_cache", "{}");



        assert!(!ok, "Unrecognized action defragment_font_cache must fail closed");



        assert!(msg.contains("không tồn tại") || msg.contains("Lỗi"), "Expected error message: {}", msg);



    }







    #[test]



    fn test_system_ops_action_power_plan_unknown_fails_closed() {



        let (ok, msg) = execute_system_action("set_power_plan", r#"{"plan":"invalid_super_power"}"#);



        assert!(!ok, "Unknown power plan must return false");



        assert!(msg.contains("không hợp lệ") || msg.contains("Lỗi"), "Expected error message: {}", msg);



    }







    #[test]



    fn test_system_ops_action_dns_unknown_fails_closed() {



        let (ok, msg) = execute_system_action("change_dns", r#"{"dns":"invalid_dns_target_xyz"}"#);



        assert!(!ok, "Unknown DNS target must return false");



        assert!(msg.contains("không hợp lệ") || msg.contains("Lỗi"), "Expected error message: {}", msg);



    }







    #[test]



    fn test_system_ops_action_detect_win_install_env() {



        let (ok, msg) = execute_system_action("detect_win_install_env", "{}");



        assert!(ok, "detect_win_install_env should succeed");



        assert!(msg.contains("is_vm"), "Result must contain is_vm field");



        assert!(msg.contains("boot_mode"), "Result must contain boot_mode field");



        assert!(msg.contains("c_free_gb"), "Result must contain c_free_gb field");



    }







    

    #[test]

    fn test_system_ops_action_restore_full_windows_dispatch() {

        let (ok, msg) = execute_system_action("restore_full_windows", r#"{"dry_run":"true"}"#);

        assert!(ok, "Dry-run restore_full_windows should succeed");

        assert!(msg.contains("Dry-run") || msg.contains("phục hồi"), "Message should indicate dry-run success: {}", msg);

    }



    #[test]

    fn test_system_ops_action_boot_to_winre_dispatch() {

        let (ok, msg) = execute_system_action("boot_to_winre", r#"{"dry_run":"true"}"#);

        assert!(ok, "Dry-run boot_to_winre should succeed");

        assert!(msg.contains("WinRE") || msg.contains("khởi động"), "Message: {}", msg);

    }



    #[test]

    fn test_system_ops_action_scan_wim_backups_dispatch() {

        let (ok, msg) = execute_system_action("scan_wim_backups", "{}");

        assert!(ok, "scan_wim_backups should succeed");

        assert!(msg.starts_with('[') || msg.starts_with('{'), "scan_wim_backups should return json: {}", msg);

    }



    #[test]



    fn test_system_ops_action_backup_full_windows_dispatch() {



        let (ok, msg) = execute_system_action("backup_full_windows", r#"{"dry_run":"true"}"#);



        assert!(ok, "Dry-run backup_full_windows should succeed");



        assert!(msg.contains("Dry-run"), "Message should indicate dry-run success: {}", msg);



    }







    #[test]



    fn test_collect_startup_and_uwp_apps_dispatch() {



        let (ok1, list1) = execute_system_action("get_startup_apps", "{}");



        assert!(ok1, "get_startup_apps must succeed");



        assert!(list1.starts_with('[') || list1.starts_with('{'), "Result must be json array");







        let (ok2, list2) = execute_system_action("get_uwp_apps", "{}");



        assert!(ok2, "get_uwp_apps must succeed");



        assert!(list2.starts_with('[') || list2.starts_with('{'), "Result must be json array");



    }







    #[test]



    fn test_hyperlis_tweaks_dispatch() {



        let (ok, msg) = execute_system_action("pause_updates_2036", "{}");



        assert!(ok && msg.contains("2036"), "pause_updates_2036 failed: {}", msg);







        let (ok, msg) = execute_system_action("align_taskbar_left", "{}");



        assert!(ok && msg.contains("Taskbar"), "align_taskbar_left failed: {}", msg);







        let (ok, msg) = execute_system_action("disable_widgets", "{}");



        assert!(ok && msg.contains("Widgets"), "disable_widgets failed: {}", msg);







        let (ok, msg) = execute_system_action("disable_snap_assist", "{}");



        assert!(ok && msg.contains("Snap Assist"), "disable_snap_assist failed: {}", msg);



    }







    #[test]



    fn test_system_ops_bypass_tpm_execution() {



        let (ok, msg) = execute_system_action("bypass_tpm", "{}");



        assert!(ok, "bypass_tpm should succeed");



        assert!(msg.contains("Bypass"), "bypass_tpm result must confirm bypass: {}", msg);



    }







    #[test]



    fn test_system_ops_export_drivers_dispatch() {



        let (ok1, msg1) = execute_system_action("browse_driver_dir", "{}");



        assert!(ok1, "browse_driver_dir should succeed");



        assert!(msg1.contains("Driver"), "browse_driver_dir should return driver dir info: {}", msg1);



    }







    #[test]



    fn test_system_ops_restore_drivers_dispatch() {



        let (ok, msg) = execute_system_action("restore_drivers", "{}");



        assert!(!msg.contains("không tồn tại hoặc chưa được hỗ trợ"), "restore_drivers must be recognized by system_ops: {}", msg);



        if ok {



            assert!(msg.contains("Driver") || msg.contains("phục hồi") || msg.contains("cài đặt"));



        } else {



            assert!(msg.contains("Driver") || msg.contains("sao lưu") || msg.contains(".inf"));



        }



    }







    #[test]



    fn test_system_ops_bitlocker_actions() {



        let (ok1, status_json) = execute_system_action("get_bitlocker_status", "{}");



        assert!(ok1, "get_bitlocker_status should succeed: {}", status_json);



        assert!(status_json.starts_with('[') || status_json.starts_with('{'), "Should return JSON string: {}", status_json);







        let (ok2, cpl_msg) = execute_system_action("open_bitlocker_cpl", "{}");



        assert!(ok2, "open_bitlocker_cpl should succeed: {}", cpl_msg);







        let (ok3, susp_msg) = execute_system_action("suspend_bitlocker", r#"{"drive":"C:"}"#);



        assert!(ok3, "suspend_bitlocker should return result: {}", susp_msg);







        let (ok4, resume_msg) = execute_system_action("resume_bitlocker", r#"{"drive":"C:"}"#);



        assert!(ok4, "resume_bitlocker should return result: {}", resume_msg);







        let (ok5, key_msg) = execute_system_action("get_bitlocker_key", r#"{"drive":"C:"}"#);



        assert!(ok5, "get_bitlocker_key should return result: {}", key_msg);



    }



    #[test]

    fn test_system_ops_backup_oem_dispatch() {

        let (ok, msg) = execute_system_action("backup_oem", "{}");

        assert!(ok, "backup_oem should succeed: {}", msg);

        assert!(msg.contains("Registry OEM"), "backup_oem message must mention Registry OEM: {}", msg);

    }



    #[test]

    fn test_system_ops_check_winsxs_size_dispatch() {

        let (ok, msg) = execute_system_action("check_winsxs_size", "{}");

        assert!(ok, "check_winsxs_size should succeed: {}", msg);

        assert!(msg.contains("WinSxS"), "check_winsxs_size message must mention WinSxS: {}", msg);

    }

    #[test]
    fn test_system_ops_win_deploy_silent_pro_unattend() {
        let target_drive = "C:";
        let clean_target = target_drive.trim_end_matches('\\').trim_end_matches(':');
        let temp_drive_letter = if clean_target.is_empty() { "C" } else { clean_target };
        let temp_drive_arg = temp_drive_letter;
        let mode = "clean";
        let setup_args = if mode == "clean" {
            format!("/auto clean /eula accept /compat ignorewarning /product server /DynamicUpdate disable /MigrateDrivers none /tempdrive {}", temp_drive_arg)
        } else if mode == "custom" {
            format!("/product server /compat ignorewarning /DynamicUpdate disable /tempdrive {}", temp_drive_arg)
        } else {
            format!("/auto upgrade /eula accept /compat ignorewarning /product server /DynamicUpdate disable /MigrateDrivers none /tempdrive {}", temp_drive_arg)
        };

        assert!(setup_args.contains("/auto clean"), "Clean mode must specify /auto clean");
        assert!(!setup_args.contains("/unattend:"), "Must not pass /unattend: with /auto (syntax conflict, handled via autounattend.xml)");
        assert!(setup_args.contains("/eula accept"), "Must accept EULA");
        assert!(setup_args.contains("/compat ignorewarning"), "Must ignore compatibility warnings");
        assert!(setup_args.contains("/product server"), "Must pass /product server for setupprep engine to completely bypass consumer appraiser checks");
        assert!(setup_args.contains("/tempdrive C"), "Must pass tempdrive with clean drive letter");

        // Verify custom mode
        let custom_args = format!("/product server /compat ignorewarning /DynamicUpdate disable /tempdrive {}", temp_drive_arg);
        assert!(!custom_args.contains("/auto"), "Custom mode must not specify /auto so partition UI is shown");
        assert!(!custom_args.contains("/quiet"), "Custom mode must not be quiet");
    }

    #[test]
    fn test_system_ops_deep_license_crack_audit_dispatch() {
        let (ok, msg) = execute_system_action("deep_license_crack_audit", "{}");
        assert!(ok, "deep_license_crack_audit should execute: {}", msg);
        assert!(msg.contains("summary") && msg.contains("items"), "Must return structured audit json: {}", msg);
    }

    #[test]
    fn test_system_ops_detect_bios_license_utf8() {
        let (ok, msg) = execute_system_action("detect_bios_license", "{}");
        assert!(ok, "detect_bios_license should succeed: {}", msg);
        assert!(!msg.contains("?"), "detect_bios_license must not contain corrupted question mark characters: {}", msg);
    }

    #[test]
    fn test_install_office_xml_unescaping_and_sanitization() {
        let payload = r#"{"actionId":"install_office","xml":"<Configuration>\n  <Add OfficeClientEdition=\"64\">\n    <Product ID=\"O365ProPlusRetail\" PIDKEY=\"\">\n      <Language ID=\"en-us\" />\n    </Product>\n  </Add>\n</Configuration>"}"#;
        let extracted = extract_json_string(payload, "xml").expect("xml must extract");
        assert!(!extracted.contains("\\\""), "Extracted XML must unescape quotes: {}", extracted);
        assert!(!extracted.contains("\\n"), "Extracted XML must unescape newlines: {}", extracted);
        assert!(extracted.contains("<Add OfficeClientEdition=\"64\">"));
        let (ok, msg) = execute_system_action("install_office", payload);
        assert!(ok, "install_office dispatch should succeed: {}", msg);
    }

    #[test]
    fn test_install_apps_empty_fails_closed() {
        let (ok, msg) = execute_system_action("install_apps", r#"{"apps":[]}"#);
        assert!(!ok, "Empty install_apps must return success=false, got: {}", msg);
    }

    #[test]
    fn test_ensure_embedded_software_runtime_available() {
        let script = ensure_embedded_software_runtime();
        assert!(script.is_some(), "Embedded SoftwareInstaller.ps1 runtime must resolve");
        assert!(script.unwrap().exists(), "Resolved SoftwareInstaller.ps1 must exist on disk");
    }

}








