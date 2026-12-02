#Requires -Version 5.1
# Restores original Discord & Zalo shortcuts and HKCU\Run entries cleanly.

$ErrorActionPreference = "Continue"
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent $ScriptDir
$BackupFile = Join-Path $RepoRoot "backup_chat_apps\hkcu_run_backup.json"
$runKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"

if (Test-Path -LiteralPath $BackupFile) {
    $snap = Get-Content -LiteralPath $BackupFile -Raw | ConvertFrom-Json
    if ($snap.Discord) { Set-ItemProperty -Path $runKey -Name "Discord" -Value $snap.Discord -Type String }
    if ($snap.Zalo) { Set-ItemProperty -Path $runKey -Name "Zalo" -Value $snap.Zalo -Type String }
}

$wsh = New-Object -ComObject WScript.Shell
$desktop = [Environment]::GetFolderPath("Desktop")
$startMenu = [Environment]::GetFolderPath("Programs")

$taskBarDir = Join-Path $env:APPDATA "Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"
$discordDir = Join-Path $env:LOCALAPPDATA "Discord"

foreach ($lnk in @((Join-Path $desktop "Discord.lnk"), (Join-Path $startMenu "Discord Inc\Discord.lnk"), (Join-Path $taskBarDir "Discord.lnk"))) {
    if (Test-Path -LiteralPath $lnk) {
        $sc = $wsh.CreateShortcut($lnk)
        $sc.Arguments = if ($lnk.StartsWith($taskBarDir, [System.StringComparison]::OrdinalIgnoreCase)) { "" } else { "--processStart Discord.exe" }
        if (Test-Path -LiteralPath $discordDir) { $sc.WorkingDirectory = $discordDir }
        $sc.Save()
    }
}

$zaloStartupLnk = Join-Path ([Environment]::GetFolderPath("Startup")) "ZaloCustomTheme.lnk"
if (Test-Path -LiteralPath $zaloStartupLnk) {
    Remove-Item -LiteralPath $zaloStartupLnk -Force -ErrorAction SilentlyContinue
}

$zaloBaseDir = Join-Path $env:LOCALAPPDATA "Programs\Zalo"
$zaloStable = Join-Path $zaloBaseDir "Zalo.exe"
$zaloVbs = Join-Path $ScriptDir "launch_zalo_cdp.vbs"
if (Test-Path -LiteralPath $zaloVbs) {
    Remove-Item -LiteralPath $zaloVbs -Force -ErrorAction SilentlyContinue
}

foreach ($lnk in @((Join-Path $desktop "Zalo.lnk"), (Join-Path $startMenu "Zalo.lnk"), (Join-Path $startMenu "Zalo\Zalo.lnk"), (Join-Path $taskBarDir "Zalo.lnk"))) {
    if (Test-Path -LiteralPath $lnk) {
        $sc = $wsh.CreateShortcut($lnk)
        if (Test-Path -LiteralPath $zaloStable) {
            $sc.TargetPath = $zaloStable
            $sc.WorkingDirectory = $zaloBaseDir
            $sc.IconLocation = "$zaloStable,0"
        }
        $sc.Arguments = ""
        $sc.Save()
    }
}

Write-Host "[OK] Da khoi phuc shortcut & Run goc cho Discord va Zalo." -ForegroundColor Green
