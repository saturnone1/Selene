# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
param([Parameter(Mandatory)][string]$Msi)
$ErrorActionPreference = 'Stop'
$arch = if ($env:SELENE_ARCH) { $env:SELENE_ARCH } else { 'x64' }
$required = (Get-Content -Raw "$PSScriptRoot/ffmpeg-9.1-$arch.json" | ConvertFrom-Json).PSObject.Properties.Name
$required += @('moon151.dll', 'moon151-cli.exe', 'Main.qml', 'Shell.qml', 'Web.qml', 'WebLink.qml')
$installer = New-Object -ComObject WindowsInstaller.Installer
$db = $installer.OpenDatabase((Resolve-Path -LiteralPath $Msi).Path, 0)
$view = $db.OpenView('SELECT `File`.`FileName`, `Component`.`Directory_`, `File`.`FileSize` FROM `File`, `Component` WHERE `File`.`Component_` = `Component`.`Component`')
$view.Execute()
$folders = @{}
while ($row = $view.Fetch()) {
    $name = ($row.StringData(1) -split '\|')[-1]
    if ($row.IntegerData(3) -gt 0 -and $row.StringData(2) -eq 'INSTALLFOLDER' -and ($name -eq 'Selene.exe' -or $name -in $required)) {
        $folders[$name] = $row.StringData(2)
    }
}
$view.Close()
if (!$folders['Selene.exe']) { throw 'MSI lacks Selene.exe' }
foreach ($file in $required) {
    if ($folders[$file] -ne $folders['Selene.exe']) { throw "MSI lacks $file beside Selene.exe" }
}
