# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
$env:RUSTUP_HOME='E:\dev\rust\rustup'
$env:CARGO_HOME='E:\dev\rust\cargo'
$env:PATH="$env:CARGO_HOME\bin;$PSScriptRoot\bin;$env:PATH"
$env:MOONLIGHT_FFMPEG="$PSScriptRoot\bin\ffmpeg.exe"
$env:OPENSSL_INCLUDE_DIR='C:\msys64\ucrt64\include'
$env:OPENSSL_LIB_DIR="$PSScriptRoot\target\ssl"
$env:OPENSSL_LIBS='libssl:libcrypto'
$env:OPENSSL_STATIC='0'
New-Item -ItemType Directory -Force $env:OPENSSL_LIB_DIR | Out-Null
$vc=(Get-ChildItem 'C:/Program Files/Microsoft Visual Studio/*/*/VC/Tools/MSVC/*/bin/Hostx64/x64/lib.exe' | Sort-Object FullName | Select-Object -Last 1).DirectoryName
foreach($name in 'libssl','libcrypto'){
  $dll="$name-3-x64.dll"
  $def="$env:OPENSSL_LIB_DIR\$name.def"
  @("LIBRARY $dll","EXPORTS")+@(& "$vc\dumpbin.exe" /exports "bin\$dll" | ForEach-Object {if($_ -match '^\s+\d+\s+[A-F0-9]+\s+[A-F0-9]+\s+(\w+)'){$Matches[1]}}) | Set-Content -Encoding ascii $def
  & "$vc\lib.exe" /nologo /machine:x64 /def:$def /out:"$env:OPENSSL_LIB_DIR\$name.lib"
  if($LASTEXITCODE){throw "Import library failed"}
}
cargo build --release --locked --example moon151 --bin moonlight-workspace
if($LASTEXITCODE){throw "Engine build failed"}
Copy-Item target/release/examples/moon151.dll bin -Force

Copy-Item target/release/moonlight-workspace.exe bin/moon151-cli.exe -Force
} finally { Pop-Location }
