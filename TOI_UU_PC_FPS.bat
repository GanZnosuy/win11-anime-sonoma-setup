@echo off
chcp 65001 >nul
title TOI UU PC & TANG FPS ALL-IN-ONE
if exist "%~dp0pc_optimizer\pc_optimizer.ps1" (
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0pc_optimizer\pc_optimizer.ps1" %*
    exit /b %ERRORLEVEL%
)
if exist "%USERPROFILE%\.antigravity_boot\pc_optimizer\pc_optimizer.ps1" (
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%USERPROFILE%\.antigravity_boot\pc_optimizer\pc_optimizer.ps1" %*
    exit /b %ERRORLEVEL%
)
echo [LOI] Khong tim thay pc_optimizer\pc_optimizer.ps1. Hay chay SETUP_ALL_IN_ONE.bat truoc!
pause
exit /b 1
