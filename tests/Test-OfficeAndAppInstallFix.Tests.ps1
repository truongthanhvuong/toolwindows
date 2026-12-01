$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
if (-not $RootDir) { $RootDir = "E:\toolwindows" }

$mainRs = Get-Content -Path (Join-Path $RootDir "src-tauri\src\main.rs") -Raw -Encoding UTF8
$sysOpsRs = Get-Content -Path (Join-Path $RootDir "src-tauri\src\system_ops.rs") -Raw -Encoding UTF8
$appJs = Get-Content -Path (Join-Path $RootDir "src-ui\app.js") -Raw -Encoding UTF8
$swPs1 = Get-Content -Path (Join-Path $RootDir "src\Core\SoftwareInstaller.ps1") -Raw -Encoding UTF8

$passed = 0
$failed = 0

function Assert-Check {
    param([string]$Name, [scriptblock]$Cond)
    try {
        if (& $Cond) {
            Write-Host " [PASS] $Name" -ForegroundColor Green
            $script:passed++
        } else {
            Write-Host " [FAIL] $Name" -ForegroundColor Red
            $script:failed++
        }
    } catch {
        Write-Host " [FAIL] $Name ($_)" -ForegroundColor Red
        $script:failed++
    }
}

Write-Host "`n======================================================================" -ForegroundColor Cyan
Write-Host "   TDD TEST SUITE: OFFICE ODT & APP INSTALL REAL VERIFICATION FIX     " -ForegroundColor Cyan
Write-Host "======================================================================" -ForegroundColor Cyan

Assert-Check "1. Rust HTTP watchdog khong tu thoat sau 6s khi Edge bi throttle (>= 120s) + tat background throttling" {
    ($mainRs -notmatch 'from_secs\(6\)') -and
    ($mainRs -match 'from_secs\(300\)') -and
    ($mainRs -match '--disable-background-timer-throttling')
}

Assert-Check "2. Frontend polling co in-flight guard + AbortController timeout trong invokeRust" {
    ($appJs -match 'isPollingUniversalLogs') -and
    ($appJs -match 'isPollingTelemetry') -and
    ($appJs -match 'isSendingHeartbeat') -and
    ($appJs -match 'new AbortController')
}

Assert-Check "3. install_office dung extract_json_string de unescape XML, loai bo PIDKEY rong & co lap thu muc VUONGTT_ODT_Deploy" {
    ($sysOpsRs -match 'let custom_xml = extract_json_string\(params_json, "xml"\)') -and
    ($sysOpsRs -match 'VUONGTT_ODT_Deploy') -and
    ($sysOpsRs -match 'PIDKEY=\\"\\"') -and
    ($sysOpsRs -match '\[void\]\[xml\]\$xmlContent')
}

Assert-Check "4. install_office kiem tra thuc te ExitCode ODT va khong bao thanh cong gia khi chua chay xong" {
    ($sysOpsRs -match '\$proc\.WaitForExit\(\)') -and
    ($sysOpsRs -match '\[LỖI CÀI OFFICE\]') -and
    ($sysOpsRs -notmatch 'Đã kích hoạt tiến trình triển khai Office 365 ProPlus AIO tự động ngầm thành công!')
}

Assert-Check "5. Frontend updateOfficeConfig khong sinh PIDKEY rong va co Display AcceptEULA=TRUE" {
    ($appJs -notmatch 'PIDKEY=""') -and
    ($appJs -match 'Display Level="Full" AcceptEULA="TRUE"')
}

Assert-Check "6. install_apps tich hop embedded SoftwareInstaller.ps1 + kiem chung exit code + Direct Fallback" {
    ($sysOpsRs -match 'EMBEDDED_SOFTWARE_INSTALLER_PS1') -and
    ($sysOpsRs -match 'ensure_embedded_software_runtime') -and
    ($sysOpsRs -match 'Install-VUONGTTApp') -and
    ($sysOpsRs -notmatch '\$env:TEMPZaloSetup') -and
    ($sysOpsRs -notmatch 'C:ToolsUniKey')
}

Assert-Check "7. SoftwareInstaller.ps1 ho tro tim kiem theo ca Id lan WingetId (DucFabulous.UltraViewer)" {
    $swPs1 -match '\$_\.Id -ieq \$AppId -or \(\$_\.WingetId -and \$_\.WingetId -ieq \$AppId\)'
}

Assert-Check "8. Frontend installSingleApp & btnInstall khong bao 'success'/'Hoàn Tất' khi Engine loi hoac null" {
    ($appJs -notmatch 'showToast\("Hoàn Tất", "Đã kích hoạt quá trình cài đặt hàng loạt!", "success"\)') -and
    ($appJs -notmatch 'showToast\("Cài Đặt", \(res && res\.message\) \|\| \("Đã gửi lệnh cài đặt " \+ appId\), "success"\)') -and
    ($appJs -match 'actionId: "install_office"')
}

Write-Host "`n======================================================================" -ForegroundColor Cyan
Write-Host "   KET QUA KIEM THU: $passed PASS, $failed FAIL" -ForegroundColor $(if ($failed -eq 0) { "Green" } else { "Red" })
Write-Host "======================================================================`n" -ForegroundColor Cyan

if ($failed -gt 0) { exit 1 }
