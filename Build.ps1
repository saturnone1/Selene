# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
param([switch]$StageOnly,[switch]$Finalize,[string]$EngineBin='engine/bin',[string]$FFmpegDir=$EngineBin,[switch]$SkipEngine,[switch]$Dev,[string]$Version=(Get-Content -Raw "$PSScriptRoot/app/version.txt").Trim(),[string]$Id=("151-"+(Get-Date -Format yyyyMMdd-HHmmss)))
$ErrorActionPreference='Stop'
$priorPath=$env:PATH
$priorHash=$env:PYTHONHASHSEED
$priorEpoch=$env:SOURCE_DATE_EPOCH
Push-Location $PSScriptRoot
try {
    if ($Id -notmatch '^[A-Za-z0-9_-]+$') {throw 'Invalid build id'}
    $stage="$PSScriptRoot\.staging\$Id"
    $dest="$PSScriptRoot\builds\$Id"
    if (Test-Path -LiteralPath $dest) {throw 'Build already exists'}
    $python="$PSScriptRoot\.venv\Scripts\python.exe"
    if (!$Finalize) {
        if (!(Test-Path .venv/Scripts/python.exe)) { python -m venv .venv }
        & $python -m pip install --index-url https://pypi.org/simple -r ui/requirements.txt
        if ($LASTEXITCODE) {throw 'Python dependencies failed'}
        if (!$SkipEngine) { & ./engine/Build.ps1; Set-Location $PSScriptRoot }
        if (!(Test-Path "$EngineBin/moon151.dll")) {throw 'Missing moon151.dll'}
        if ($Dev) {return}
        & $python scripts/ffmpeg_runtime.py $FFmpegDir
        if ($LASTEXITCODE) {throw 'Supply the pinned x64 FFmpeg runtime with -FFmpegDir'}
        if (Test-Path $stage) {throw 'Staging folder already exists'}
        $env:PATH="$PSScriptRoot\.venv\Scripts;$env:SystemRoot\System32;$env:SystemRoot"
        $env:PYTHONHASHSEED="0"
        $env:SOURCE_DATE_EPOCH="1735689600"
        & $python scripts/version_info.py $Version "$PSScriptRoot\.cache\version-info.txt"
        if ($LASTEXITCODE) {throw 'Version details failed'}
        & $python -m PyInstaller --windowed --onedir --name Selene --distpath $stage --workpath .cache/work --specpath .cache --icon "$PSScriptRoot\ui\assets\icon\moonlight.ico" --version-file "$PSScriptRoot\.cache\version-info.txt" ui/main.py
        if ($LASTEXITCODE) {throw 'Packaging failed'}
        $bin="$stage\Selene"
        Copy-Item "$EngineBin/*" $bin -Recurse
        & $python scripts/ffmpeg_runtime.py $bin --source $FFmpegDir
        if ($LASTEXITCODE) {throw 'FFmpeg staging failed'}
        Copy-Item ui/*.qml,ui/assets $bin -Recurse
        Copy-Item *.cmd $bin
        New-Item -ItemType Directory "$bin/licenses" | Out-Null
        Get-ChildItem .venv/Lib/site-packages/*.dist-info -Directory | Where-Object {
            $_.Name -match '^(pyside6_|shiboken6-|pyinstaller-)'
        } | ForEach-Object {
            Copy-Item "$($_.FullName)/licenses" "$bin/licenses/$($_.Name)" -Recurse
        }
        Set-Content "$bin/build-id.txt" $Id -Encoding ascii
        if ($StageOnly) {Write-Output $bin; return}
    }
    if ((Resolve-Path -LiteralPath $stage).Path -ne $stage -or [IO.Path]::GetFullPath($dest) -ne $dest) {throw 'Unexpected build path'}
    if ((Get-Content "$stage/Selene/build-id.txt") -ne $Id) {throw 'Stage ID mismatch'}
    if (!(Test-Path $python)) { $python='python' }
    & $python scripts/ffmpeg_runtime.py "$stage/Selene"
    if ($LASTEXITCODE) {throw 'Invalid staged FFmpeg runtime'}
    New-Item -ItemType Directory -Force -Path "$PSScriptRoot/builds" | Out-Null
    Move-Item -LiteralPath $stage -Destination $dest
    $bin="$dest\Selene"
    $evidence=New-Item -ItemType Directory -Force -Path "handoff/ui/$Id"
    Get-ChildItem -LiteralPath $bin -File -Recurse | Get-FileHash | Select-Object Hash,@{Name='Path';Expression={$_.Path.Substring($bin.Length+1)}} | Export-Csv "$evidence/manifest.csv" -NoTypeInformation
    Set-Content current.txt $Id -Encoding ascii
    Write-Output $bin
} finally {
    $env:PATH=$priorPath
    $env:PYTHONHASHSEED=$priorHash
    $env:SOURCE_DATE_EPOCH=$priorEpoch
    Pop-Location
}

