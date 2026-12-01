#Requires -Version 5.1
# Enables CDP ports on Discord (9223) and Zalo (9224) shortcuts & HKCU\Run
# so Antigravity Theme Daemon syncs Anime live wallpaper/glass themes automatically.
param(
    [switch]$RestartApps
)

$ErrorActionPreference = "Continue"
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent $ScriptDir
$BackupDir = Join-Path $RepoRoot "backup_chat_apps"
New-Item -Path $BackupDir -ItemType Directory -Force | Out-Null

$runKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$backupFile = Join-Path $BackupDir "hkcu_run_backup.json"
$runProps = Get-ItemProperty -Path $runKey -ErrorAction SilentlyContinue

if (-not (Test-Path -LiteralPath $backupFile)) {
    $snap = [ordered]@{
        Discord = if ($runProps -and $runProps.PSObject.Properties.Name -contains "Discord") { [string]$runProps.Discord } else { $null }
        Zalo    = if ($runProps -and $runProps.PSObject.Properties.Name -contains "Zalo") { [string]$runProps.Zalo } else { $null }
    }
    $snap | ConvertTo-Json | Set-Content -Path $backupFile -Encoding UTF8
}

$discordUpdate = Join-Path $env:LOCALAPPDATA "Discord\Update.exe"
if (Test-Path -LiteralPath $discordUpdate) {
    Set-ItemProperty -Path $runKey -Name "Discord" -Value "`"$discordUpdate`" --processStart Discord.exe --process-start-args `"--start-inactive --remote-debugging-port=9223 --remote-allow-origins=*`"" -Type String
}

$wsh = New-Object -ComObject WScript.Shell
$desktop = [Environment]::GetFolderPath("Desktop")
$startMenu = [Environment]::GetFolderPath("Programs")
$startupDir = [Environment]::GetFolderPath("Startup")

$zaloBaseDir = Join-Path $env:LOCALAPPDATA "Programs\Zalo"
$zaloStable = Join-Path $zaloBaseDir "Zalo.exe"
$zaloVbs = Join-Path $ScriptDir "launch_zalo_cdp.vbs"
$zaloStartupLnk = Join-Path $startupDir "ZaloCustomTheme.lnk"
$hasZalo = (Test-Path -LiteralPath $zaloStable) -or (Get-ChildItem -Path $zaloBaseDir -Directory -Filter "Zalo-*" -ErrorAction SilentlyContinue | Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName "Zalo.exe") } | Select-Object -First 1)

if ($hasZalo) {
    $zaloVbsContent = @'
Set fso = CreateObject("Scripting.FileSystemObject")
Set sh = CreateObject("WScript.Shell")
baseDir = sh.ExpandEnvironmentStrings("%LOCALAPPDATA%\Programs\Zalo")
bestExe = ""
bestVer = ""

Function CompareVer(a, b)
    pa = Split(a, ".")
    pb = Split(b, ".")
    n = UBound(pa)
    If UBound(pb) > n Then n = UBound(pb)
    For i = 0 To n
        va = 0: vb = 0
        If i <= UBound(pa) Then
            If IsNumeric(pa(i)) Then va = CLng(pa(i))
        End If
        If i <= UBound(pb) Then
            If IsNumeric(pb(i)) Then vb = CLng(pb(i))
        End If
        If va > vb Then CompareVer = 1 : Exit Function
        If va < vb Then CompareVer = -1 : Exit Function
    Next
    CompareVer = 0
End Function

If fso.FolderExists(baseDir) Then
    For Each subFolder In fso.GetFolder(baseDir).SubFolders
        nm = subFolder.Name
        If LCase(Left(nm, 5)) = "zalo-" Then
            cand = fso.BuildPath(subFolder.Path, "Zalo.exe")
            If fso.FileExists(cand) Then
                ver = Mid(nm, 6)
                If bestExe = "" Or CompareVer(ver, bestVer) > 0 Then
                    bestExe = cand
                    bestVer = ver
                End If
            End If
        End If
    Next
    If bestExe = "" Then
        fallbackExe = fso.BuildPath(baseDir, "Zalo.exe")
        If fso.FileExists(fallbackExe) Then bestExe = fallbackExe
    End If
End If

If bestExe <> "" Then
    sh.CurrentDirectory = fso.GetParentFolderName(bestExe)
    sh.Run """" & bestExe & """ --remote-debugging-port=9224 --remote-allow-origins=*", 1, False
End If
'@
    Set-Content -Path $zaloVbs -Value $zaloVbsContent -Encoding ASCII
    Remove-ItemProperty -Path $runKey -Name "Zalo" -ErrorAction SilentlyContinue
    $scZaloStartup = $wsh.CreateShortcut($zaloStartupLnk)
    $scZaloStartup.TargetPath = "wscript.exe"
    $scZaloStartup.Arguments = "`"$zaloVbs`""
    $scZaloStartup.WorkingDirectory = $zaloBaseDir
    if (Test-Path -LiteralPath $zaloStable) { $scZaloStartup.IconLocation = "$zaloStable,0" }
    $scZaloStartup.Save()
}

foreach ($lnk in @((Join-Path $desktop "Discord.lnk"), (Join-Path $startMenu "Discord Inc\Discord.lnk"))) {
    if (Test-Path -LiteralPath $lnk) {
        $sc = $wsh.CreateShortcut($lnk)
        $sc.Arguments = "--processStart Discord.exe --process-start-args `"--remote-debugging-port=9223 --remote-allow-origins=*`""
        $sc.Save()
    }
}

foreach ($lnk in @((Join-Path $desktop "Zalo.lnk"), (Join-Path $startMenu "Zalo\Zalo.lnk"))) {
    if ($hasZalo -and (Test-Path -LiteralPath $lnk)) {
        $sc = $wsh.CreateShortcut($lnk)
        $sc.TargetPath = "wscript.exe"
        $sc.Arguments = "`"$zaloVbs`""
        $sc.WorkingDirectory = $zaloBaseDir
        if (Test-Path -LiteralPath $zaloStable) { $sc.IconLocation = "$zaloStable,0" }
        $sc.Save()
    }
}

# Restart theme_daemon via Desktop explorer.exe so it stays alive after script exits
$pidFile = Join-Path $RepoRoot "daemon.pid"
& powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $ScriptDir "install-win.ps1")
$antigravityStartupLnk = Join-Path $startupDir "AntigravityCustomTheme.lnk"
if (Test-Path -LiteralPath $antigravityStartupLnk) {
    if (Test-Path -LiteralPath $pidFile) {
        $oldPid = (Get-Content -LiteralPath $pidFile -Raw -ErrorAction SilentlyContinue).Trim()
        if ($oldPid -match '^\d+$') { Stop-Process -Id ([int]$oldPid) -Force -ErrorAction SilentlyContinue }
        Remove-Item -LiteralPath $pidFile -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 250
    }
    Start-Process -FilePath "explorer.exe" -ArgumentList "`"$antigravityStartupLnk`""
    for ($i = 0; $i -lt 16; $i++) {
        Start-Sleep -Milliseconds 250
        if (Test-Path -LiteralPath $pidFile) {
            $newPid = (Get-Content -LiteralPath $pidFile -Raw -ErrorAction SilentlyContinue).Trim()
            if ($newPid -match '^\d+$' -and (Get-Process -Id ([int]$newPid) -ErrorAction SilentlyContinue)) { break }
        }
    }
}

if ($RestartApps) {
    if (Test-Path -LiteralPath $discordUpdate) {
        Get-Process -Name "Discord" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 400
        $discordLnk = @((Join-Path $desktop "Discord.lnk"), (Join-Path $startMenu "Discord Inc\Discord.lnk")) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
        if ($discordLnk) {
            Start-Process -FilePath "explorer.exe" -ArgumentList "`"$discordLnk`""
        } else {
            Start-Process -FilePath $discordUpdate -ArgumentList @('--processStart', 'Discord.exe', '--process-start-args', '"--remote-debugging-port=9223 --remote-allow-origins=*"')
        }
    }
    if ($hasZalo -and (Test-Path -LiteralPath $zaloVbs)) {
        Get-Process -Name "Zalo" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 600
        if (Test-Path -LiteralPath $zaloStartupLnk) {
            Start-Process -FilePath "explorer.exe" -ArgumentList "`"$zaloStartupLnk`""
        } else {
            Start-Process -FilePath "wscript.exe" -ArgumentList "`"$zaloVbs`""
        }
    }
}

Write-Host "[OK] Da cau hinh dong bo Anime Theme cho Discord (9223) + Zalo (9224)." -ForegroundColor Green
