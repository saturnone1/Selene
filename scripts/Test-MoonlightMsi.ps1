# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
param([Parameter(Mandatory)][string]$Msi)
$ErrorActionPreference = 'Stop'
$required = (Get-Content -Raw "$PSScriptRoot/ffmpeg-8.1.2-x64.json" | ConvertFrom-Json).PSObject.Properties.Name
$installer = New-Object -ComObject WindowsInstaller.Installer
$db = $installer.OpenDatabase((Resolve-Path -LiteralPath $Msi).Path, 0)
$view = $db.OpenView('SELECT `File`.`FileName`, `Component`.`Directory_`, `File`.`FileSize` FROM `File`, `Component` WHERE `File`.`Component_` = `Component`.`Component`')
$view.Execute()
$folders = @{}
while ($row = $view.Fetch()) {
    $name = ($row.StringData(1) -split '\|')[-1]
    if ($row.IntegerData(3) -gt 0 -and ($name -eq 'Moonlight.exe' -or $name -in $required)) {
        $folders[$name] = $row.StringData(2)
    }
}
$view.Close()
if (!$folders['Moonlight.exe']) { throw 'MSI lacks Moonlight.exe' }
foreach ($file in $required) {
    if ($folders[$file] -ne $folders['Moonlight.exe']) { throw "MSI lacks $file beside Moonlight.exe" }
}
