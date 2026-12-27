# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
param([Parameter(Mandatory)][string]$Version, [ValidateSet('x64','arm64')][string]$Arch = 'x64')
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$tools = "$PWD/.build-tools"
# Read by the packaging scripts. ARM64 must be built on an ARM64 PC.
$env:SELENE_ARCH = $Arch
New-Item -ItemType Directory -Force $tools | Out-Null
function Expand-VerifiedArchive($Name, $Url, $Hash) {
    $zip = "$tools/$Name.zip"
    if (!(Test-Path $zip) -or (Get-FileHash $zip).Hash -ne $Hash) {
        curl.exe -fLsS --retry 3 -o $zip $Url
        if ($LASTEXITCODE -or (Get-FileHash $zip).Hash -ne $Hash) { throw "Invalid download: $Name" }
    }
    Expand-Archive $zip "$tools/$Name" -Force
}
# Use month-end FFmpeg builds only: BtbN deletes daily builds after about two weeks.
if ($Arch -eq 'arm64') {
Expand-VerifiedArchive deps 'https://github.com/moonlight-stream/moonlight-qt-deps/releases/download/v27/Windows-ARM64.zip' '336AC0BBFD1DF94B16BB3F69CAC6BDCF0E40439F1C5D8717CEF0DC2FAB074416'
Expand-VerifiedArchive ff 'https://github.com/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-11-30-12-45/ffmpeg-n9.1-7-gb19b76de55-winarm64-lgpl-9.1.zip' '9567D114632DFF266A5A28AF73F2A75AED3F363543F40C67B3286C37C436DEB3'
} else {
Expand-VerifiedArchive deps 'https://github.com/moonlight-stream/moonlight-qt-deps/releases/download/v27/Windows-x64.zip' '7DDF7857275F602FE342854A5EF458D0BDDBCA7A6DC409D266475149DFF2EF59'
Expand-VerifiedArchive ff 'https://github.com/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-11-30-12-45/ffmpeg-n9.1-7-gb19b76de55-win64-lgpl-9.1.zip' 'B6542FBB6D391BAB3C52F77210E2403B3804B90241C3099F8497D8F4CA772536'
}
$packages = @{
    'wix' = 'A94DD42AE1FB56B32DA180E2173CEDA4F0D10B4C8871C5EE59ECB502131A1EB6'
    'wixtoolset.bal.wixext' = '3C012FAD4301AEDB9C3EB85F66DBB58103B38D84A8D5A1E46B9A998C6D220D66'
    'wixtoolset.firewall.wixext' = '1A852369FB9C5EA9AA83D29AC40C9BF4D2564B5E516955E28643D6471DE56239'
    'wixtoolset.ui.wixext' = 'E92C4DDAC5D17F5360291AB856C676E19FD92AF14DAFFB5D5D4B8E1E9C716B47'
}
foreach ($pkg in $packages.Keys) {
    Expand-VerifiedArchive $pkg "https://api.nuget.org/v3-flatcontainer/$pkg/4.0.6/$pkg.4.0.6.nupkg" $packages[$pkg]
}
$runtime = "$tools/runtime-$([guid]::NewGuid())"
New-Item -ItemType Directory $runtime | Out-Null
Copy-Item engine/bin/LICENSE-*.txt $runtime
$lib = "$tools/deps/lib/$Arch"
$libraries = if ($Arch -eq 'arm64') { 'libssl-3-arm64.dll','libcrypto-3-arm64.dll','SDL3.dll' }
    else { 'avcodec-63.dll','avformat-63.dll','avutil-61.dll','swscale-10.dll','dav1d.dll','libssl-3-x64.dll','libcrypto-3-x64.dll','SDL3.dll' }
foreach ($file in $libraries) {
    Copy-Item "$lib/$file" $runtime
}
Copy-Item "$lib/opus.dll" "$runtime/libopus-0.dll"
Copy-Item "$tools/ff/*/bin/ffmpeg.exe" $runtime
Copy-Item "$tools/ff/*/LICENSE.txt" "$runtime/LICENSE-FFmpeg.txt"
$env:OPENSSL_INCLUDE_DIR = "$tools/deps/include/$Arch"
$env:OPENSSL_LIB_DIR = $lib
$env:OPENSSL_LIBS = 'libssl:libcrypto'
$env:OPENSSL_STATIC = '0'
$env:CARGO_TARGET_DIR = "$tools/target"
cargo build --manifest-path engine/Cargo.toml --release --locked --example moon151 --bin moonlight-workspace
if ($LASTEXITCODE) { throw 'Engine build failed' }
Copy-Item "$tools/target/release/examples/moon151.dll" $runtime
Copy-Item "$tools/target/release/moonlight-workspace.exe" "$runtime/moon151-cli.exe"
$id = "installer-$([guid]::NewGuid())"
& ./Build.ps1 -StageOnly -SkipEngine -EngineBin $runtime -Id $id -Version $Version
$env:DOTNET_ROLL_FORWARD = 'Major'
$wixBin = if ($Arch -eq 'arm64') { 'wix.dll' } else { 'wix.exe' }
python scripts/build-windows-installers.py $Version Moonlight --workspace-root . --moonlight-dir ".staging/$id/Selene" --wix "$tools/wix/tools/net6.0/any/$wixBin" --wix-extensions $tools
if ($LASTEXITCODE) { throw 'Selene installer build failed' }
