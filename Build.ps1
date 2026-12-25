param([switch]$StageOnly,[switch]$Finalize,[string]$EngineBin='engine/bin',[switch]$SkipEngine,[switch]$Dev,[string]$Id=("151-"+(Get-Date -Format yyyyMMdd-HHmmss)))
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
    if (!$Finalize) {
        if (!(Test-Path .venv/Scripts/python.exe)) { python -m venv .venv }
        $python="$PSScriptRoot\.venv\Scripts\python.exe"
        & $python -m pip install --index-url https://pypi.org/simple -r ui/requirements.txt
        if ($LASTEXITCODE) {throw 'Python dependencies failed'}
        if (!$SkipEngine) { & ./engine/Build.ps1; Set-Location $PSScriptRoot }
        if (!(Test-Path "$EngineBin/moon151.dll")) {throw 'Missing moon151.dll'}
        if ($Dev) {return}
        if (Test-Path $stage) {throw 'Staging folder already exists'}
        $env:PATH="$PSScriptRoot\.venv\Scripts;$env:SystemRoot\System32;$env:SystemRoot"
        $env:PYTHONHASHSEED="0"
        $env:SOURCE_DATE_EPOCH="1735689600"
        & $python -m PyInstaller --windowed --onedir --name Moonlight --distpath $stage --workpath .cache/work --specpath .cache --icon "$PSScriptRoot\ui\assets\icon\moonlight.ico" ui/main.py
        if ($LASTEXITCODE) {throw 'Packaging failed'}
        $bin="$stage\Moonlight"
        Copy-Item "$EngineBin/*" $bin -Recurse
        Copy-Item ui/*.qml,ui/assets $bin -Recurse
        Copy-Item *.cmd $bin
        Set-Content "$bin/build-id.txt" $Id -Encoding ascii
        if ($StageOnly) {Write-Output $bin; return}
    }
    if ((Resolve-Path -LiteralPath $stage).Path -ne $stage -or [IO.Path]::GetFullPath($dest) -ne $dest) {throw 'Unexpected build path'}
    if ((Get-Content "$stage/Moonlight/build-id.txt") -ne $Id) {throw 'Stage ID mismatch'}
    New-Item -ItemType Directory -Force -Path "$PSScriptRoot/builds" | Out-Null
    Move-Item -LiteralPath $stage -Destination $dest
    $bin="$dest\Moonlight"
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

