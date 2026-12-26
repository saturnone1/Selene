@echo off
setlocal
if /i not "%~1"=="Release" (
    echo The Selene workspace installer supports Release only. Use scripts\build-selene.ps1 -Version X.Y.Z.
    exit /b 1
)
set /p VERSION=<"%~dp0..\app\version.txt"
pwsh -NoProfile -File "%~dp0build-selene.ps1" -Version "%VERSION%"
exit /b %ERRORLEVEL%
