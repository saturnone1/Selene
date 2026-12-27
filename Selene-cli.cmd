@REM SPDX-License-Identifier: GPL-3.0-only
@REM Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
@echo off
REM Runs a Selene command, waits for it and passes on its exit code. Selene.exe alone does not make the prompt wait.
setlocal EnableExtensions DisableDelayedExpansion
set "BIN=%~dp0"
if exist "%BIN%Selene.exe" goto launch
set /p ID=<"%~dp0current.txt"
set "BIN=%~dp0builds\%ID%\Selene\"
:launch
"%BIN%Selene.exe" %*
exit /b %errorlevel%
