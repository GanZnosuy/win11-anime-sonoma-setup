#Requires -Version 5.1
$ErrorActionPreference = "Continue"

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = New-Object Security.Principal.WindowsPrincipal($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Start-Process powershell.exe -Verb RunAs -ArgumentList @(
        "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "`"$PSCommandPath`""
    )
    exit 0
}

$BootDir = Join-Path $env:USERPROFILE ".antigravity_boot"
$WinlogonKey = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon"
$BackupFile = Join-Path $BootDir "userinit_backup.txt"

Write-Host "=== KHOI PHUC CAU HINH WINDOWS GOC ===" -ForegroundColor Yellow

# 1. Restore Winlogon\Userinit
$origUserinit = "C:\Windows\system32\userinit.exe,"
if (Test-Path -LiteralPath $BackupFile) {
    $saved = (Get-Content -LiteralPath $BackupFile -Raw).Trim()
    if ($saved -match "userinit\.exe") {
        $origUserinit = $saved
    }
}
Set-ItemProperty -Path $WinlogonKey -Name "Userinit" -Value $origUserinit -Type String
Write-Host "[OK] Userinit = $origUserinit" -ForegroundColor Green

# 2. Restore boot spinner + LockScreen + Policies
bcdedit /deletevalue "{globalsettings}" custom:16000067 2>$null | Out-Null
Remove-ItemProperty -Path "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP" -Name "LockScreenImagePath","LockScreenImageUrl","LockScreenImageStatus" -ErrorAction SilentlyContinue
Remove-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\System" -Name "DisableAcrylicBackgroundOnLogon" -ErrorAction SilentlyContinue
Remove-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Personalization" -Name "NoLockScreen" -ErrorAction SilentlyContinue
Write-Host "[OK] Da khoi phuc Boot Spinner & LockScreen Windows goc." -ForegroundColor Green

# 3. Stop running boot/daemon processes and remove startup shortcut
Get-Process -Name "antigravity-boot-welcome","antigravity-theme-studio" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
$startupLnk = Join-Path ([Environment]::GetFolderPath("Startup")) "AntigravityCustomTheme.lnk"
if (Test-Path -LiteralPath $startupLnk) {
    Remove-Item -LiteralPath $startupLnk -Force
    Write-Host "[OK] Da xoa Startup shortcut AntigravityCustomTheme.lnk" -ForegroundColor Green
}
Unregister-ScheduledTask -TaskName "Antigravity_Game_Boost" -Confirm:$false -ErrorAction SilentlyContinue
$chatRestore = Join-Path $env:USERPROFILE "antigravity-custom-theme-mod\scripts\restore_discord_zalo_theme.ps1"
if (Test-Path -LiteralPath $chatRestore) {
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $chatRestore
}

Write-Host ""
Write-Host "Windhawk van duoc giu nguyen (co the tat/go trong Settings -> Apps neu muon)." -ForegroundColor Cyan
pause
