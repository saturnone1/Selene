@echo off
setlocal EnableExtensions DisableDelayedExpansion
set "BIN=%~dp0"
if exist "%BIN%Moonlight.exe" goto launch
set /p ID=<"%~dp0current.txt"
set "BIN=%~dp0builds\%ID%\Moonlight\"
:launch
set "PATH=%BIN%;%SystemRoot%\System32;%SystemRoot%"
set "MOONLIGHT_FFMPEG=%BIN%ffmpeg.exe"
for %%O in (--pair --applist --describe-app --capture-app --probe-local) do if /i "%~1"=="%%O" goto diagnostic
"%BIN%Moonlight.exe" --mode default --offline-start %*
exit /b %errorlevel%

:diagnostic
"%BIN%moon151-cli.exe" %*
exit /b %errorlevel%

