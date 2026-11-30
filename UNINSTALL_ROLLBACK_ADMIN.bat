@echo off
title Rollback Win11 Anime Sonoma Setup
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0restore_all.ps1" %*
