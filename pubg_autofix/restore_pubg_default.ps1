#Requires -Version 5.1
# c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\pubg_autofix\restore_pubg_default.ps1
# Restores PUBG config backups and reverts kernel tweaks

$ErrorActionPreference = "Continue"

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = New-Object Security.Principal.WindowsPrincipal($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Start-Process powershell.exe -Verb RunAs -ArgumentList @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "`"$PSCommandPath`"")
    exit 0
}

$BaseDir = Split-Path -Parent $PSCommandPath
$PidFile = Join-Path $BaseDir "pubg_governor.pid"
if (Test-Path $PidFile) {
    $pidVal = (Get-Content $PidFile -Raw).Trim()
    if ($pidVal -match '^\d+$') {
        Stop-Process -Id ([int]$pidVal) -Force -ErrorAction SilentlyContinue
    }
    Remove-Item $PidFile -Force -ErrorAction SilentlyContinue
}

$cfgDir = "$env:LOCALAPPDATA\TslGame\Saved\Config\WindowsNoEditor"
foreach ($name in @("GameUserSettings.ini", "Engine.ini")) {
    $orig = Join-Path $cfgDir $name
    $bak = "$orig.pre_autofix_backup"
    if (Test-Path $bak) {
        if (Test-Path $orig) { (Get-Item $orig).IsReadOnly = $false }
        Copy-Item $bak $orig -Force
        Write-Host "[+] Restored $name from backup." -ForegroundColor Green
    }
}

Remove-Item "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\TslGame.exe\PerfOptions" -Recurse -Force -ErrorAction SilentlyContinue
Remove-ItemProperty -Path "HKLM:\SOFTWARE\Microsoft\Windows\Dwm" -Name "OverlayTestMode" -ErrorAction SilentlyContinue

$pubgExe = "C:\Program Files (x86)\Steam\steamapps\common\PUBG\TslGame\Binaries\Win64\TslGame.exe"
Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers" -Name $pubgExe -ErrorAction SilentlyContinue

Write-Host "DA KHOI PHUC CAU HINH PUBG GOC!" -ForegroundColor Cyan
Start-Sleep -Seconds 3
