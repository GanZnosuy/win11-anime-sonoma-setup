#Requires -Version 5.1
# c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\pubg_autofix\pubg_autofix_admin.ps1
# PUBG Progressive FPS-Drop & Stutter Auto-Fix (Admin + GameUserSettings + Governor)

param(
    [switch]$NoLaunch
)

$ErrorActionPreference = "Continue"

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = New-Object Security.Principal.WindowsPrincipal($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    $argList = @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "`"$PSCommandPath`"")
    if ($NoLaunch) { $argList += "-NoLaunch" }
    Start-Process powershell.exe -Verb RunAs -ArgumentList $argList
    exit 0
}

$BaseDir = Split-Path -Parent $PSCommandPath
$PyExe = "C:\Users\vuong\AppData\Local\Programs\Python\Python312\python.exe"
$PywExe = "C:\Users\vuong\AppData\Local\Programs\Python\Python312\pythonw.exe"
if (-not (Test-Path $PyExe)) { $PyExe = "python" }
if (-not (Test-Path $PywExe)) { $PywExe = "pythonw" }

$memBefore = Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory
Write-Host "=== PUBG AUTO-FIX FPS & STUTTER (RTX 5060 + i5-14400F) ===" -ForegroundColor Cyan
Write-Host "Available RAM Before: $($memBefore.AvailableMBytes) MB | Standby: $([math]::Round($memBefore.StandbyCacheNormalPriorityBytes/1MB,1)) MB"

# 1. Close running PUBG cleanly BEFORE patching INI so it doesn't overwrite on exit
$tslRunning = Get-Process -Name "TslGame" -ErrorAction SilentlyContinue
$shouldRelaunch = $false
if ($tslRunning) {
    Write-Host "[1/6] Closing running TslGame.exe before patching config..." -ForegroundColor Yellow
    Stop-Process -Name "TslGame","ExecPubg" -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 3
    $shouldRelaunch = $true
} else {
    Write-Host "[1/6] TslGame.exe not running. Clearing idle background RAM hogs..." -ForegroundColor Yellow
}

# Stop unrelated heavy clients (NEVER touch Antigravity or language_server)
foreach ($hog in @("RiotClientServices", "Riot Client", "RiotClientUx", "MuMuPlayer", "MuMuVMMHeadless", "MuMuManager")) {
    Get-Process -Name $hog -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}

# 2. Patch GameUserSettings.ini & Engine.ini
Write-Host "[2/6] Patching PUBG GameUserSettings.ini & Engine.ini..." -ForegroundColor Yellow
& $PyExe "$BaseDir\patch_pubg_config.py"

# 3. Clean stale DX/Crash caches (skip locked files safely)
Write-Host "[3/6] Cleaning NVIDIA DXCache, D3DSCache, and PUBG Crashes/Logs..." -ForegroundColor Yellow
$cacheDirs = @(
    "$env:LOCALAPPDATA\NVIDIA\DXCache",
    "$env:LOCALAPPDATA\D3DSCache",
    "$env:LOCALAPPDATA\TslGame\Saved\Crashes",
    "$env:LOCALAPPDATA\TslGame\Saved\Logs"
)
foreach ($dir in $cacheDirs) {
    if (Test-Path $dir) {
        Get-ChildItem $dir -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }
}

# 4. Kernel, MPO, Fullscreen Optimizations, Power & Pagefile tuning
Write-Host "[4/6] Applying Kernel Priority, MPO Off, FSO Disable & Pagefile tuning..." -ForegroundColor Yellow
$ifeoPath = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\TslGame.exe\PerfOptions"
New-Item -Path $ifeoPath -Force | Out-Null
Set-ItemProperty -Path $ifeoPath -Name "CpuPriorityClass" -Value 3 -Type DWord
Set-ItemProperty -Path $ifeoPath -Name "IoPriority" -Value 3 -Type DWord

$pubgExe = "C:\Program Files (x86)\Steam\steamapps\common\PUBG\TslGame\Binaries\Win64\TslGame.exe"
$layersPath = "HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers"
New-Item -Path $layersPath -Force | Out-Null
Set-ItemProperty -Path $layersPath -Name $pubgExe -Value "~ DISABLEDXMAXIMIZEDWINDOWEDMODE" -Type String

$dwmPath = "HKLM:\SOFTWARE\Microsoft\Windows\Dwm"
New-Item -Path $dwmPath -Force | Out-Null
Set-ItemProperty -Path $dwmPath -Name "OverlayTestMode" -Value 5 -Type DWord

$ActivePlan = "d61df290-a036-4dc1-b071-e1ecbf872c87"
powercfg /setactive $ActivePlan 2>$null | Out-Null
powercfg -setacvalueindex SCHEME_CURRENT SUB_PCIEXPRESS ASPM 0 2>$null | Out-Null
powercfg -setacvalueindex SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMIN 100 2>$null | Out-Null
powercfg -setacvalueindex SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMAX 100 2>$null | Out-Null
powercfg /setactive SCHEME_CURRENT 2>$null | Out-Null

$pf = Get-CimInstance Win32_PageFileSetting -Filter "Name='C:\\pagefile.sys'" -ErrorAction SilentlyContinue
if (-not $pf -or $pf.MaximumSize -lt 16384) {
    try {
        $cs = Get-CimInstance Win32_ComputerSystem
        if ($cs.AutomaticManagedPagefile) {
            Set-CimInstance -InputObject $cs -Property @{ AutomaticManagedPagefile = $false } | Out-Null
        }
        $pf2 = Get-CimInstance Win32_PageFileSetting -Filter "Name='C:\\pagefile.sys'" -ErrorAction SilentlyContinue
        if ($pf2) {
            Set-CimInstance -InputObject $pf2 -Property @{ InitialSize = 16384; MaximumSize = 16384 } | Out-Null
        } else {
            New-CimInstance -ClassName Win32_PageFileSetting -Property @{ Name = "C:\pagefile.sys"; InitialSize = 16384; MaximumSize = 16384 } | Out-Null
        }
        Write-Host "  [+] Pagefile C:\pagefile.sys set to 16384 MB (16 GB) - reboot later if still capped." -ForegroundColor DarkCyan
    } catch {
        Write-Host "  [!] Pagefile update skipped: $($_.Exception.Message)" -ForegroundColor DarkYellow
    }
}

# 5. Stop conflicting Valo governor if active & launch PUBG Anti-Stutter Governor
Write-Host "[5/6] Purging Standby RAM and starting PUBG Anti-Stutter Governor..." -ForegroundColor Yellow
$valoPidFile = "c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\pc_valo_tiktok_optimizer\governor.pid"
if (Test-Path $valoPidFile) {
    $oldValoPid = (Get-Content $valoPidFile -Raw).Trim()
    if ($oldValoPid -match '^\d+$') {
        Stop-Process -Id ([int]$oldValoPid) -Force -ErrorAction SilentlyContinue
    }
    Remove-Item $valoPidFile -Force -ErrorAction SilentlyContinue
}

& $PyExe "$BaseDir\pubg_antistutter_governor.py" --purge-now | Out-Null
Start-Process $PywExe -ArgumentList "`"$BaseDir\pubg_antistutter_governor.py`" --daemon" -WindowStyle Hidden

$memAfter = Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory
Write-Host "[6/6] Available RAM After: $($memAfter.AvailableMBytes) MB | Standby: $([math]::Round($memAfter.StandbyCacheNormalPriorityBytes/1MB,1)) MB" -ForegroundColor Green

if (-not $NoLaunch -and ($shouldRelaunch -or -not (Get-Process -Name "TslGame" -ErrorAction SilentlyContinue))) {
    Write-Host "[+] Launching PUBG via Steam (AppID 578080)..." -ForegroundColor Green
    Start-Process "steam://rungameid/578080"
}

Write-Host "HOAN TAT AUTO-FIX PUBG FPS!" -ForegroundColor Green
Start-Sleep -Seconds 3
