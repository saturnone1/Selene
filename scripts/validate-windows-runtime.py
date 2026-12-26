# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Inspect offline Windows payloads without loading their EXEs or DLLs."""
from pathlib import Path
import argparse
import json
import struct


def pe_imports(path: Path):
    """Read normal/delayed imports and reject truncated or wrong-architecture PEs."""
    data = path.read_bytes()
    def unpack(fmt, offset):
        if offset < 0 or offset + struct.calcsize(fmt) > len(data):
            raise ValueError('truncated PE structure')
        return struct.unpack_from(fmt, data, offset)
    def string(offset):
        end = data.find(b'\0', offset, min(len(data), offset + 4096))
        if end < 0:
            raise ValueError('unterminated import name')
        name = data[offset:end].decode('ascii')
        if not name or Path(name).name != name or '/' in name or '\\' in name:
            raise ValueError('invalid import name')
        return name
    try:
        if data[:2] != b'MZ':
            raise ValueError('not a PE file')
        pe, = unpack('<I', 60)
        if data[pe:pe + 4] != b'PE\0\0':
            raise ValueError('missing PE signature')
        machine, count = unpack('<HH', pe + 4)
        optional_size, = unpack('<H', pe + 20)
        optional = pe + 24
        magic, = unpack('<H', optional)
        if machine != 0x8664 or magic != 0x20b:
            raise ValueError('expected a Windows x64 PE file')
        if optional_size < 112:
            raise ValueError('invalid optional header size')
        image_base, = unpack('<Q', optional + 24)
        headers_size, = unpack('<I', optional + 60)
        directory_count, = unpack('<I', optional + 108)
        sections = []
        for index in range(count):
            base = optional + optional_size + index * 40
            virtual_size, address, raw_size, raw = unpack('<IIII', base + 8)
            sections.append((address, max(virtual_size, raw_size), raw, raw_size))
        def rva_offset(rva, length=1):
            if 0 <= rva < headers_size and rva + length <= min(headers_size, len(data)):
                return rva
            for address, size, raw, raw_size in sections:
                delta = rva - address
                if 0 <= delta and delta + length <= min(size, raw_size) and raw + delta + length <= len(data):
                    return raw + delta
            raise ValueError('import address outside file-backed sections')
        imports = set()
        for directory, stride in ((1, 20), (13, 32)):
            if directory >= directory_count:
                continue
            if 112 + (directory + 1) * 8 > optional_size:
                raise ValueError('data directory outside optional header')
            address, size = unpack('<II', optional + 112 + directory * 8)
            if not address:
                continue
            terminated = False
            for index in range(size // stride):
                fields = unpack('<' + 'I' * (stride // 4), rva_offset(address + index * stride, stride))
                if not any(fields):
                    terminated = True
                    break
                name = fields[3] if directory == 1 else fields[1]
                if directory == 13 and not (fields[0] & 1):
                    name -= image_base
                imports.add(string(rva_offset(name)))
            if not terminated:
                raise ValueError('unterminated import directory')
        return imports
    except (ValueError, UnicodeError, struct.error) as error:
        raise RuntimeError(f'{path.name}: {error}') from error


def missing_pe_dependencies(payload: Path, system_dlls: Path | None = None):
    """Inspect every plugin against the target OS catalog, never this PC's System32."""
    catalog = system_dlls or Path(__file__).with_name('windows-system-dlls.json')
    system = {name.lower() for name in json.loads(catalog.read_text(encoding='utf-8'))['libraries']}
    files = [p for p in payload.rglob('*') if p.is_file() and p.suffix.lower() in ('.exe', '.dll', '.pyd')]
    if not files:
        raise RuntimeError('No Windows executable files in payload')
    root_files = {p.name.lower() for p in payload.iterdir() if p.is_file()}
    internal = payload / '_internal'
    # PyInstaller sets the DLL directory to _internal. PySide adds its Qt binary directory.
    frozen = {p.name.lower() for p in internal.glob('*.dll')}
    qt = {p.name.lower() for p in (internal / 'PySide6').glob('*.dll')}
    qt.update(p.name.lower() for p in (internal / "shiboken6").glob("*.dll"))
    errors = []
    for path in files:
        siblings = {p.name.lower() for p in path.parent.iterdir() if p.is_file()}
        if path.is_relative_to(internal):
            siblings.update(frozen)
            if path.is_relative_to(internal / 'PySide6'):
                siblings.update(qt)
        for name in sorted(pe_imports(path)):
            low = name.lower()
            if low.startswith(('api-ms-', 'ext-ms-')) or low in system or low in root_files or low in siblings:
                continue
            errors.append((path.relative_to(payload).as_posix(), name))
    return errors


def validate_pe_dependencies(payload: Path, system_dlls: Path | None = None):
    errors = missing_pe_dependencies(payload, system_dlls)
    if errors:
        raise RuntimeError('Missing Windows runtime dependencies:\n' + '\n'.join(f'{source} -> {name}' for source, name in errors))


def validate_runtime(payload: Path, system_dlls: Path | None = None):
    required = ['Moonlight.exe', 'SDL2.dll', 'platforms/qwindows.dll']
    sdl = payload / 'SDL2.dll'
    if sdl.is_file() and b'sdl3.dll' in sdl.read_bytes().lower():
        required.append('SDL3.dll')
    missing = [name for name in required if not (payload / name).is_file() or not (payload / name).stat().st_size]
    if not any((payload / 'tls' / name).is_file() and (payload / 'tls' / name).stat().st_size
               for name in ['qschannelbackend.dll', 'qopensslbackend.dll']):
        missing.append('a Qt TLS backend (qschannelbackend.dll or qopensslbackend.dll)')
    if missing:
        raise RuntimeError('Moonlight runtime payload is incomplete: ' + ', '.join(missing))
    validate_pe_dependencies(payload, system_dlls)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    parser.add_argument('--system-dlls', type=Path, help='Windows inbox DLL catalog for the target OS')
    args = parser.parse_args()
    try:
        validate_runtime(args.directory, args.system_dlls)
    except (RuntimeError, OSError, ValueError) as error:
        parser.exit(1, str(error) + '\n')
    print('Windows runtime dependencies verified')
