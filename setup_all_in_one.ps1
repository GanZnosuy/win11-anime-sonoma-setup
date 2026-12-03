#Requires -Version 5.1
param(
    [switch]$SkipWindhawk,
    [switch]$SkipFluentFlyout,
    [switch]$SkipBoot,
    [switch]$SkipAntigravityTheme,
    [switch]$SkipPubg,
    [switch]$OverwriteBootAssets,
    [switch]$DirectToPin
)

$ErrorActionPreference = "Continue"

function Ensure-Admin {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($identity)
    if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        return
    }
    $argList = @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "`"$PSCommandPath`"")
    if ($SkipWindhawk) { $argList += "-SkipWindhawk" }
    if ($SkipFluentFlyout) { $argList += "-SkipFluentFlyout" }
    if ($SkipBoot) { $argList += "-SkipBoot" }
    if ($SkipAntigravityTheme) { $argList += "-SkipAntigravityTheme" }
    if ($SkipPubg) { $argList += "-SkipPubg" }
    if ($OverwriteBootAssets) { $argList += "-OverwriteBootAssets" }
    if ($DirectToPin) { $argList += "-DirectToPin" }
    Start-Process powershell.exe -Verb RunAs -ArgumentList $argList
    exit 0
}

function Find-FFmpegExe {
    $cmd = Get-Command ffmpeg -ErrorAction SilentlyContinue
    if ($cmd -and (Test-Path -LiteralPath $cmd.Source)) {
        return $cmd.Source
    }
    $wingetDir = Join-Path $env:LOCALAPPDATA "Microsoft\WinGet\Packages"
    if (Test-Path -LiteralPath $wingetDir) {
        $found = Get-ChildItem -LiteralPath $wingetDir -Filter "ffmpeg.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($found) { return $found.FullName }
    }
    return $null
}

function Copy-FileIfMissingOrForced {
    param([string]$Src, [string]$Dst, [switch]$ForceCopy)
    if (-not (Test-Path -LiteralPath $Src)) { return }
    if ($ForceCopy -or -not (Test-Path -LiteralPath $Dst)) {
        Copy-Item -LiteralPath $Src -Destination $Dst -Force
    }
}

Ensure-Admin

$BundleRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$BootDir = Join-Path $env:USERPROFILE ".antigravity_boot"
$ThemeInstallDir = Join-Path $env:USERPROFILE "antigravity-custom-theme-mod"
$DesktopDir = [Environment]::GetFolderPath("Desktop")
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)

Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host "  TOI UU PC TOAN DIEN: FPS + WINDHAWK + SONOMA ANIME UI   " -ForegroundColor Cyan
Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host "  UserProfile : $env:USERPROFILE" -ForegroundColor Gray
Write-Host "  BundleRoot  : $BundleRoot" -ForegroundColor Gray
Write-Host ""

# ------------------------------------------------------------------
# [1/4] WINDHAWK v1.7.3 + 23 MODS + FULL STYLER CONFIG
# ------------------------------------------------------------------
if (-not $SkipWindhawk) {
    Write-Host "[1/4] Installing & restoring Windhawk + 23 mods..." -ForegroundColor Yellow
    $whExe = @(
        "C:\Program Files\Windhawk\windhawk.exe",
        "C:\Program Files (x86)\Windhawk\windhawk.exe"
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1

    if (-not $whExe) {
        Write-Host "  -> Installing Windhawk via winget..." -ForegroundColor White
        winget install -e --id RamenSoftware.Windhawk --accept-package-agreements --accept-source-agreements
        $whExe = @(
            "C:\Program Files\Windhawk\windhawk.exe",
            "C:\Program Files (x86)\Windhawk\windhawk.exe"
        ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    }

    Stop-Service -Name "Windhawk" -Force -ErrorAction SilentlyContinue
    Get-Process -Name "windhawk" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500

    $whSrc = Join-Path $BundleRoot "windhawk"
    $whData = "C:\ProgramData\Windhawk"
    New-Item -Path "$whData\ModsSource" -ItemType Directory -Force | Out-Null
    New-Item -Path "$whData\Engine\Mods" -ItemType Directory -Force | Out-Null

    if (Test-Path -LiteralPath "$whSrc\ModsSource") {
        Copy-Item -Path "$whSrc\ModsSource\*" -Destination "$whData\ModsSource" -Recurse -Force
    }
    if (Test-Path -LiteralPath "$whSrc\Engine\Mods") {
        Copy-Item -Path "$whSrc\Engine\Mods\*" -Destination "$whData\Engine\Mods" -Recurse -Force
    }
    if (Test-Path -LiteralPath "$whSrc\userprofile.json") {
        Copy-Item -LiteralPath "$whSrc\userprofile.json" -Destination "$whData\userprofile.json" -Force
    }
    $whReg = Join-Path $whSrc "windhawk_hklm.reg"
    if (Test-Path -LiteralPath $whReg) {
        reg.exe import "$whReg" | Out-Null
    }

    Start-Service -Name "Windhawk" -ErrorAction SilentlyContinue
    if ($whExe) {
        Start-Process -FilePath $whExe -ArgumentList "-tray-only" -ErrorAction SilentlyContinue
    }
    Write-Host "  [OK] Windhawk mods & settings restored." -ForegroundColor Green
} else {
    Write-Host "[1/4] Skipped Windhawk (-SkipWindhawk)." -ForegroundColor DarkGray
}

# ------------------------------------------------------------------
# [1b/4] FLUENTFLYOUT v2.15 (ACRYLIC MEDIA/VOLUME/LOCK FLYOUTS + 20-BAR VISUALIZER)
# ------------------------------------------------------------------
if (-not $SkipFluentFlyout) {
    Write-Host "[1b/4] Installing & restoring FluentFlyout settings..." -ForegroundColor Yellow
    $ffPkg = Get-AppxPackage -Name "unchihugo.FluentFlyout" -ErrorAction SilentlyContinue
    if (-not $ffPkg) {
        Write-Host "  -> Installing FluentFlyout via winget (msstore)..." -ForegroundColor White
        winget install -e --id 9N45NSM4TNBP --source msstore --accept-package-agreements --accept-source-agreements
        $ffPkg = Get-AppxPackage -Name "unchihugo.FluentFlyout" -ErrorAction SilentlyContinue
    }
    $ffCfgSrc = Join-Path $BundleRoot "fluentflyout\settings.xml"
    if (Test-Path -LiteralPath $ffCfgSrc) {
        $ffStoreDir = Join-Path $env:LOCALAPPDATA "Packages\unchihugo.FluentFlyout_69b7b6qge1ahj\LocalCache\Roaming\FluentFlyout"
        if (Test-Path -LiteralPath (Split-Path -Parent (Split-Path -Parent $ffStoreDir))) {
            New-Item -Path $ffStoreDir -ItemType Directory -Force | Out-Null
            Copy-Item -LiteralPath $ffCfgSrc -Destination (Join-Path $ffStoreDir "settings.xml") -Force
        }
        $ffPortableDir = Join-Path $env:APPDATA "FluentFlyout"
        New-Item -Path $ffPortableDir -ItemType Directory -Force | Out-Null
        Copy-Item -LiteralPath $ffCfgSrc -Destination (Join-Path $ffPortableDir "settings.xml") -Force
        Write-Host "  [OK] FluentFlyout settings restored." -ForegroundColor Green
    }
} else {
    Write-Host "[1b/4] Skipped FluentFlyout (-SkipFluentFlyout)." -ForegroundColor DarkGray
}

# ------------------------------------------------------------------
# [2/4] SONOMA LIVE VIDEO BOOT WELCOME + LOCK SCREEN + BOOT SPINNER
# ------------------------------------------------------------------
if (-not $SkipBoot) {
    Write-Host "[2/4] Configuring Sonoma Live Video Boot Welcome & Lock Screen..." -ForegroundColor Yellow
    New-Item -Path $BootDir -ItemType Directory -Force | Out-Null
    New-Item -Path (Join-Path $BootDir "voice") -ItemType Directory -Force | Out-Null

    $ffmpegExe = Find-FFmpegExe
    if (-not $ffmpegExe) {
        Write-Host "  -> Installing FFmpeg via winget (for 24fps live video)..." -ForegroundColor White
        winget install -e --id Gyan.FFmpeg --accept-package-agreements --accept-source-agreements
        $ffmpegExe = Find-FFmpegExe
    }
    if ($ffmpegExe) {
        [System.IO.File]::WriteAllText((Join-Path $BootDir "ffmpeg_path.txt"), $ffmpegExe, $Utf8NoBom)
    }

    $bootSrc = Join-Path $BundleRoot "boot"
    Copy-Item -LiteralPath (Join-Path $bootSrc "antigravity-boot-welcome.exe") -Destination (Join-Path $BootDir "antigravity-boot-welcome.exe") -Force
    Copy-Item -LiteralPath (Join-Path $bootSrc "antigravity-theme-studio.exe") -Destination (Join-Path $BootDir "antigravity-theme-studio.exe") -Force
    if (Test-Path -LiteralPath (Join-Path $bootSrc "voice")) {
        Copy-Item -Path (Join-Path $bootSrc "voice\*") -Destination (Join-Path $BootDir "voice") -Force
    }

    $defaultsSrc = Join-Path $bootSrc "defaults"
    if (Test-Path -LiteralPath $defaultsSrc) {
        Get-ChildItem -LiteralPath $defaultsSrc -File | ForEach-Object {
            Copy-FileIfMissingOrForced -Src $_.FullName -Dst (Join-Path $BootDir $_.Name) -ForceCopy:$OverwriteBootAssets
        }
    }
    $usernameFile = Join-Path $BootDir "username.txt"
    if (-not (Test-Path -LiteralPath $usernameFile)) {
        [System.IO.File]::WriteAllText($usernameFile, $env:USERNAME, $Utf8NoBom)
    }

    Copy-Item -LiteralPath (Join-Path $BundleRoot "restore_all.ps1") -Destination (Join-Path $BootDir "restore_all.ps1") -Force
    Copy-Item -LiteralPath (Join-Path $BundleRoot "UNINSTALL_ROLLBACK_ADMIN.bat") -Destination (Join-Path $BootDir "UNINSTALL_ROLLBACK_ADMIN.bat") -Force

    # Hide Windows boot spinner while keeping Secure Boot ON
    bcdedit /set "{globalsettings}" custom:16000067 true | Out-Null

    # Lock screen anime wallpaper + disable logon blur + Spotlight ads
    $bgImg = Join-Path $BootDir "welcome_bg.jpg"
    if (Test-Path -LiteralPath $bgImg) {
        $cspKey = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP"
        New-Item -Path $cspKey -Force | Out-Null
        Set-ItemProperty -Path $cspKey -Name "LockScreenImagePath" -Value $bgImg -Type String
        Set-ItemProperty -Path $cspKey -Name "LockScreenImageUrl" -Value $bgImg -Type String
        Set-ItemProperty -Path $cspKey -Name "LockScreenImageStatus" -Value 1 -Type DWord
    }
    $sysPol = "HKLM:\SOFTWARE\Policies\Microsoft\Windows\System"
    New-Item -Path $sysPol -Force | Out-Null
    Set-ItemProperty -Path $sysPol -Name "DisableAcrylicBackgroundOnLogon" -Value 1 -Type DWord

    if ($DirectToPin) {
        $persPol = "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Personalization"
        New-Item -Path $persPol -Force | Out-Null
        Set-ItemProperty -Path $persPol -Name "NoLockScreen" -Value 1 -Type DWord
    }

    $cdm = "HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager"
    if (Test-Path -LiteralPath $cdm) {
        Set-ItemProperty -Path $cdm -Name "RotatingLockScreenEnabled" -Value 0 -Type DWord -ErrorAction SilentlyContinue
        Set-ItemProperty -Path $cdm -Name "RotatingLockScreenOverlayEnabled" -Value 0 -Type DWord -ErrorAction SilentlyContinue
        Set-ItemProperty -Path $cdm -Name "SubscribedContent-338387Enabled" -Value 0 -Type DWord -ErrorAction SilentlyContinue
    }

    # Register Winlogon\Userinit with reversible backup
    $winlogonKey = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon"
    $backupFile = Join-Path $BootDir "userinit_backup.txt"
    $curUserinit = (Get-ItemProperty -Path $winlogonKey -Name "Userinit").Userinit
    if (-not (Test-Path -LiteralPath $backupFile)) {
        [System.IO.File]::WriteAllText($backupFile, $curUserinit, $Utf8NoBom)
    }
    $bootWelcomeExe = Join-Path $BootDir "antigravity-boot-welcome.exe"
    $targetUserinit = "C:\Windows\system32\userinit.exe,$bootWelcomeExe,"
    Set-ItemProperty -Path $winlogonKey -Name "Userinit" -Value $targetUserinit -Type String

    Write-Host "  [OK] Boot Welcome & Lock Screen installed ($BootDir)." -ForegroundColor Green
} else {
    Write-Host "[2/4] Skipped Boot Welcome (-SkipBoot)." -ForegroundColor DarkGray
}

# ------------------------------------------------------------------
# [3/4] ANTIGRAVITY CUSTOM THEME MOD + STUDIO DESKTOP SHORTCUT
# ------------------------------------------------------------------
if (-not $SkipAntigravityTheme) {
    Write-Host "[3/4] Installing Antigravity Custom Theme Mod & Studio..." -ForegroundColor Yellow
    $themeSrc = Join-Path $BundleRoot "antigravity-custom-theme-mod"
    if (Test-Path -LiteralPath $themeSrc) {
        New-Item -Path $ThemeInstallDir -ItemType Directory -Force | Out-Null
        robocopy "$themeSrc" "$ThemeInstallDir" /E /NFL /NDL /NJH /NJS /NC /NS | Out-Null
        Copy-Item -LiteralPath (Join-Path $BundleRoot "boot\antigravity-theme-studio.exe") -Destination (Join-Path $ThemeInstallDir "antigravity-theme-studio.exe") -Force

        $wshShell = New-Object -ComObject WScript.Shell
        $lnkPath = Join-Path $DesktopDir "Antigravity Theme Studio.lnk"
        $sc = $wshShell.CreateShortcut($lnkPath)
        $sc.TargetPath = Join-Path $ThemeInstallDir "antigravity-theme-studio.exe"
        $sc.WorkingDirectory = $ThemeInstallDir
        $iconPath = Join-Path $ThemeInstallDir "themes\assets\anime_studio_icon.ico"
        if (Test-Path -LiteralPath $iconPath) { $sc.IconLocation = $iconPath }
        $sc.Description = "Antigravity Anime Theme Studio"
        $sc.Save()

        $nodeCmd = Get-Command node -ErrorAction SilentlyContinue
        if ($nodeCmd) {
            $nodeMajor = [int]((& $nodeCmd.Source -p "process.versions.node.split('.')[0]").Trim())
            if ($nodeMajor -ge 22) {
                $winInstaller = Join-Path $ThemeInstallDir "scripts\install-win.ps1"
                if (Test-Path -LiteralPath $winInstaller) {
                    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $winInstaller
                }
                $chatSetup = Join-Path $ThemeInstallDir "scripts\setup_discord_zalo_theme.ps1"
                if (Test-Path -LiteralPath $chatSetup) {
                    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $chatSetup
                }
            } else {
                Write-Warning "Node.js v$nodeMajor detected (< 22). Upgrade Node >= 22 (winget install OpenJS.NodeJS.LTS) to auto-start theme daemon."
            }
        } else {
            Write-Warning "Node.js not found. Install Node >= 22 (winget install OpenJS.NodeJS.LTS) if you also run the Antigravity IDE daemon."
        }
        Write-Host "  [OK] Antigravity Theme Studio ready ($ThemeInstallDir)." -ForegroundColor Green
    }
} else {
    Write-Host "[3/4] Skipped Antigravity Theme Mod (-SkipAntigravityTheme)." -ForegroundColor DarkGray
}

# ------------------------------------------------------------------
# [4/4] UNIFIED PC & FPS OPTIMIZER (1-FILE LAUNCHER ON DESKTOP)
# ------------------------------------------------------------------
if (-not $SkipPubg) {
    Write-Host "[4/4] Installing unified PC & FPS Optimizer..." -ForegroundColor Yellow
    $optSrc = Join-Path $BundleRoot "pc_optimizer"
    $optDst = Join-Path $BootDir "pc_optimizer"
    if (Test-Path -LiteralPath $optSrc) {
        New-Item -Path $optDst -ItemType Directory -Force | Out-Null
        Copy-Item -Path "$optSrc\*" -Destination $optDst -Recurse -Force
        Copy-Item -LiteralPath (Join-Path $BundleRoot "TOI_UU_PC_FPS.bat") -Destination (Join-Path $DesktopDir "TOI_UU_PC_FPS.bat") -Force

        # Register silent elevated on-demand task so Sonoma [2] Choi game runs hidden with zero UAC/terminal popup
        $optPs1 = Join-Path $optDst "pc_optimizer.ps1"
        $taskAction = New-ScheduledTaskAction -Execute "powershell.exe" -Argument "-NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$optPs1`" -Mode All -Silent -NoLaunch"
        $taskPrincipal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Highest
        $taskSettings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit (New-TimeSpan -Minutes 5)
        Register-ScheduledTask -TaskName "Antigravity_Game_Boost" -Action $taskAction -Principal $taskPrincipal -Settings $taskSettings -Force | Out-Null

        $pyCmd = Get-Command python -ErrorAction SilentlyContinue
        $pubgCfg = Join-Path $env:LOCALAPPDATA "TslGame\Saved\Config\WindowsNoEditor\GameUserSettings.ini"
        if ($pyCmd -and (Test-Path -LiteralPath $pubgCfg)) {
            & $pyCmd.Source (Join-Path $optDst "patch_pubg_config.py")
        }
        Write-Host "  [OK] Unified PC & FPS Optimizer ready ($DesktopDir\TOI_UU_PC_FPS.bat)." -ForegroundColor Green
    }
} else {
    Write-Host "[4/4] Skipped PC & FPS Optimizer (-SkipPubg)." -ForegroundColor DarkGray
}

Write-Host ""
Write-Host "=== SETUP HOAN TAT ===" -ForegroundColor Green
Write-Host "  - Boot Welcome   : $BootDir" -ForegroundColor White
Write-Host "  - Theme Studio   : $ThemeInstallDir" -ForegroundColor White
Write-Host "  - Rollback Goc   : UNINSTALL_ROLLBACK_ADMIN.bat" -ForegroundColor White
Write-Host "  - Khuyen nghi    : Restart may de kiem tra man chao Sonoma + Windhawk." -ForegroundColor Cyan
Write-Host ""
pause
