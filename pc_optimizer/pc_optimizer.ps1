#Requires -Version 5.1
# Unified Windows 11 PC & Gaming FPS Optimizer (Vanguard / BattlEye / Secure Boot Safe)
param(
    [ValidateSet("Menu", "All", "Pubg", "Valo", "Restore")]
    [string]$Mode = "Menu",
    [switch]$NoLaunch,
    [switch]$Silent
)

$ErrorActionPreference = "Continue"

function Test-IsAdmin {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($identity)
    return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Ensure-Admin {
    if (Test-IsAdmin) { return $true }
    if ($Silent) { return $false }
    $argsList = @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "`"$PSCommandPath`"", "-Mode", $Mode)
    if ($NoLaunch) { $argsList += "-NoLaunch" }
    Start-Process powershell.exe -Verb RunAs -ArgumentList $argsList
    exit 0
}

function Set-RegDwordOrString {
    param([string]$Path, [string]$Name, $Value, [string]$Type = "DWord")
    if (-not (Test-Path -LiteralPath $Path)) { New-Item -Path $Path -Force | Out-Null }
    Set-ItemProperty -Path $Path -Name $Name -Value $Value -Type $Type
}

function Find-PythonPair {
    $py = Get-Command python -ErrorAction SilentlyContinue
    $pyw = Get-Command pythonw -ErrorAction SilentlyContinue
    $pyExe = if ($py) { $py.Source } else { Join-Path $env:LOCALAPPDATA "Programs\Python\Python312\python.exe" }
    $pywExe = if ($pyw) { $pyw.Source } else { Join-Path $env:LOCALAPPDATA "Programs\Python\Python312\pythonw.exe" }
    if (-not (Test-Path -LiteralPath $pyExe)) { $pyExe = "python" }
    if (-not (Test-Path -LiteralPath $pywExe)) { $pywExe = "pythonw" }
    return @{ Py = $pyExe; Pyw = $pywExe }
}

function Apply-KernelAndSystemBoost {
    Write-Host "[1/5] Configuring MMCSS Gaming Priority & IFEO Game Priority..." -ForegroundColor Yellow
    $sysProfile = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile"
    Set-RegDwordOrString -Path $sysProfile -Name "NetworkThrottlingIndex" -Value 0xffffffff
    Set-RegDwordOrString -Path $sysProfile -Name "SystemResponsiveness" -Value 10

    $gamesTask = "$sysProfile\Tasks\Games"
    Set-RegDwordOrString -Path $gamesTask -Name "GPU Priority" -Value 8
    Set-RegDwordOrString -Path $gamesTask -Name "Priority" -Value 6
    Set-RegDwordOrString -Path $gamesTask -Name "Scheduling Category" -Value "High" -Type "String"
    Set-RegDwordOrString -Path $gamesTask -Name "SFIO Priority" -Value "High" -Type "String"

    foreach ($exeName in @("TslGame.exe", "VALORANT-Win64-Shipping.exe")) {
        $ifeo = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\$exeName\PerfOptions"
        Set-RegDwordOrString -Path $ifeo -Name "CpuPriorityClass" -Value 3
        Set-RegDwordOrString -Path $ifeo -Name "IoPriority" -Value 3
    }

    Write-Host "[2/5] Disabling TCP Nagle Delay & MPO Overlay..." -ForegroundColor Yellow
    $tcpBase = "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces"
    Get-ChildItem -Path $tcpBase -ErrorAction SilentlyContinue | ForEach-Object {
        $props = Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue
        if (($props.DhcpIPAddress -and $props.DhcpIPAddress -ne "0.0.0.0") -or ($props.IPAddress -and $props.IPAddress -ne "0.0.0.0")) {
            Set-RegDwordOrString -Path $_.PSPath -Name "TcpAckFrequency" -Value 1
            Set-RegDwordOrString -Path $_.PSPath -Name "TCPNoDelay" -Value 1
        }
    }
    Set-RegDwordOrString -Path "HKLM:\SOFTWARE\Microsoft\Windows\Dwm" -Name "OverlayTestMode" -Value 5

    Write-Host "[3/5] Stopping background bloat & SignalRGB services (Vanguard/Antigravity untouched)..." -ForegroundColor Yellow
    foreach ($svc in @("SysMain", "DiagTrack", "SignalRgb.Service", "MapsBroker", "XblGameSave", "XboxNetApiSvc")) {
        $s = Get-Service -Name $svc -ErrorAction SilentlyContinue
        if ($s) {
            if ($s.Status -eq "Running") { Stop-Service -Name $svc -Force -ErrorAction SilentlyContinue }
            Set-Service -Name $svc -StartupType Manual -ErrorAction SilentlyContinue
        }
    }
    Get-Process -Name "SignalRgbService","SignalRgb","SignalRgbLauncher" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

    Write-Host "[4/5] Applying High/Ultimate Power Plan + PCIe ASPM Off..." -ForegroundColor Yellow
    powercfg /setactive SCHEME_MIN 2>$null | Out-Null
    powercfg -setacvalueindex SCHEME_CURRENT SUB_PCIEXPRESS ASPM 0 2>$null | Out-Null
    powercfg -setacvalueindex SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMIN 100 2>$null | Out-Null
    powercfg -setacvalueindex SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMAX 100 2>$null | Out-Null
    powercfg /setactive SCHEME_CURRENT 2>$null | Out-Null

    Write-Host "[5/5] Cleaning NVIDIA/DX shader caches & temp clutter..." -ForegroundColor Yellow
    foreach ($dir in @(
        "$env:LOCALAPPDATA\NVIDIA\DXCache",
        "$env:LOCALAPPDATA\D3DSCache",
        "$env:LOCALAPPDATA\TslGame\Saved\Crashes",
        "$env:LOCALAPPDATA\TslGame\Saved\Logs"
    )) {
        if (Test-Path -LiteralPath $dir) {
            Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

function Apply-PubgPack {
    param([hashtable]$PyPair)
    $tslRunning = Get-Process -Name "TslGame" -ErrorAction SilentlyContinue
    if ($tslRunning) {
        Stop-Process -Name "TslGame","ExecPubg" -Force -ErrorAction SilentlyContinue
        Start-Sleep -Seconds 2
    }
    $pubgExe = "C:\Program Files (x86)\Steam\steamapps\common\PUBG\TslGame\Binaries\Win64\TslGame.exe"
    if (Test-Path -LiteralPath $pubgExe) {
        Set-RegDwordOrString -Path "HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers" -Name $pubgExe -Value "~ DISABLEDXMAXIMIZEDWINDOWEDMODE" -Type "String"
    }
    $pubgPatch = Join-Path $PSScriptRoot "patch_pubg_config.py"
    $pubgCfg = Join-Path $env:LOCALAPPDATA "TslGame\Saved\Config\WindowsNoEditor\GameUserSettings.ini"
    if ((Test-Path -LiteralPath $pubgPatch) -and (Test-Path -LiteralPath $pubgCfg)) {
        Write-Host "  -> Patching PUBG GameUserSettings.ini & Engine.ini..." -ForegroundColor Cyan
        & $PyPair.Py $pubgPatch
    }
}

function Start-Governor {
    param([hashtable]$PyPair)
    $gov = Join-Path $PSScriptRoot "pc_game_governor.py"
    if (Test-Path -LiteralPath $gov) {
        & $PyPair.Py $gov --purge-now | Out-Null
        Start-Process $PyPair.Pyw -ArgumentList "`"$gov`" --daemon" -WindowStyle Hidden
        Write-Host "  -> CPU E-Core + 0.5ms Timer + Standby RAM Governor started." -ForegroundColor Green
    }
}

function Restore-WorkMode {
    param([hashtable]$PyPair)
    $gov = Join-Path $PSScriptRoot "pc_game_governor.py"
    if (Test-Path -LiteralPath $gov) {
        & $PyPair.Py $gov --restore
    }
    powercfg /setactive SCHEME_BALANCED 2>$null | Out-Null
    Write-Host "[OK] Da tat Governor, tra full CPU cores & Power Plan Balanced." -ForegroundColor Green
}

$isElevated = Ensure-Admin
$pyPair = Find-PythonPair

if ($Mode -eq "Menu" -and -not $Silent) {
    Write-Host "==========================================================" -ForegroundColor Cyan
    Write-Host "  TOI UU PC & TANG FPS ALL-IN-ONE (SECURE BOOT SAFE)" -ForegroundColor Cyan
    Write-Host "==========================================================" -ForegroundColor Cyan
    Write-Host "  [1] Toi uu PC + Game Toan Dien (Kernel + Network + Bloat + E-Core + PUBG)" -ForegroundColor Green
    Write-Host "  [2] Toi uu PUBG Anti-Stutter & Launch PUBG" -ForegroundColor Yellow
    Write-Host "  [3] Toi uu Valorant + Stream OBS (E-Core Isolate)" -ForegroundColor Yellow
    Write-Host "  [4] Khoi phuc Che do Lam Viec (Tat Governor + Tra full CPU)" -ForegroundColor White
    Write-Host ""
    do { $pick = (Read-Host "Chon [1-4]").Trim() } while ($pick -notin @("1","2","3","4"))
    switch ($pick) {
        "1" { $Mode = "All" }
        "2" { $Mode = "Pubg" }
        "3" { $Mode = "Valo" }
        "4" { $Mode = "Restore" }
    }
}

$memBefore = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory).AvailableMBytes
switch ($Mode) {
    "All" {
        if ($isElevated) { Apply-KernelAndSystemBoost }
        Apply-PubgPack -PyPair $pyPair
        Start-Governor -PyPair $pyPair
    }
    "Pubg" {
        if ($isElevated) { Apply-KernelAndSystemBoost }
        Apply-PubgPack -PyPair $pyPair
        Start-Governor -PyPair $pyPair
        if (-not $NoLaunch) { Start-Process "steam://rungameid/578080" }
    }
    "Valo" {
        if ($isElevated) { Apply-KernelAndSystemBoost }
        Start-Governor -PyPair $pyPair
        if (-not $NoLaunch) {
            $riot = "C:\Riot Games\Riot Client\RiotClientServices.exe"
            if (Test-Path -LiteralPath $riot) {
                Start-Process $riot -ArgumentList "--launch-product=valorant","--launch-patchline=live"
            }
        }
    }
    "Restore" {
        Restore-WorkMode -PyPair $pyPair
    }
}

$memAfter = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory).AvailableMBytes
Write-Host ""
Write-Host "Available RAM: $memBefore MB -> $memAfter MB" -ForegroundColor Cyan
Write-Host "HOAN TAT ($Mode)!" -ForegroundColor Green
if (-not $Silent) { pause }
