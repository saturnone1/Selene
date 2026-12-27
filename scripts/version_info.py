# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Write the PyInstaller version resource for Selene.exe. Windows shows these names in the taskbar, Task Manager and file properties."""
import argparse
from pathlib import Path


def resource(version):
    parts = [int(n) for n in version.strip().split('.')]
    if len(parts) != 3 or not all(0 <= n <= 65535 for n in parts):
        raise ValueError('Version must be major.minor.build')
    numbers = (*parts, 0)
    text = '.'.join(map(str, parts))
    strings = {
        'CompanyName': 'Selene',
        'FileDescription': 'Selene',
        'FileVersion': text,
        'InternalName': 'Selene',
        'LegalCopyright': 'Copyright (C) 2026 saturnone1 and contributors. Based on Moonlight. GPL-3.0-only.',
        'OriginalFilename': 'Selene.exe',
        'ProductName': 'Selene',
        'ProductVersion': text,
    }
    table = ', '.join(f'StringStruct({k!r}, {v!r})' for k, v in strings.items())
    return (f'VSVersionInfo(ffi=FixedFileInfo(filevers={numbers}, prodvers={numbers}, mask=0x3f, flags=0x0, OS=0x40004, '
            f'fileType=0x1, subtype=0x0, date=(0, 0)), kids=[StringFileInfo([StringTable("040904B0", [{table}])]), '
            f'VarFileInfo([VarStruct("Translation", [1033, 1200])])])\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('version')
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(resource(args.version), encoding='utf-8')
