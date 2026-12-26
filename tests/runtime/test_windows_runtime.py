# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Offline payload checks using non-executable PE fixtures."""
from pathlib import Path
import importlib.util
import struct
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('runtime', Path(__file__).resolve().parents[2] / 'scripts/validate-windows-runtime.py')
runtime = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runtime)


def pe(*imports, delay=False):
    data = bytearray(4096)
    data[:2] = b'MZ'; struct.pack_into('<I', data, 60, 128); data[128:132] = b'PE\0\0'
    struct.pack_into('<HH', data, 132, 0x8664, 1); struct.pack_into('<H', data, 148, 240)
    struct.pack_into('<H', data, 152, 0x20b); struct.pack_into('<Q', data, 176, 0x140000000)
    struct.pack_into('<I', data, 212, 512); struct.pack_into('<I', data, 260, 16)
    struct.pack_into('<IIII', data, 400, 3584, 4096, 3584, 512)
    if imports:
        stride = 32 if delay else 20
        struct.pack_into('<II', data, 264 + (13 if delay else 1) * 8, 4096, stride * (len(imports) + 1))
        cursor = 2048
        for i, name in enumerate(imports):
            encoded = name.encode('ascii') + b'\0';data[cursor:cursor + len(encoded)] = encoded
            name_rva = 4096 + cursor - 512
            if delay: struct.pack_into('<II', data, 512 + i * stride, 1, name_rva)
            else: struct.pack_into('<I', data, 512 + i * stride + 12, name_rva)
            cursor += len(encoded)
    return bytes(data)


class RuntimeTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup);self.root = Path(self.temp.name)
    def file(self, name, *imports, **options):
        path = self.root / name;path.parent.mkdir(parents=True, exist_ok=True);path.write_bytes(pe(*imports, **options));return path
    def payload(self):
        self.file('Moonlight.exe', 'Qt6Core.dll', 'Qt6Network.dll', 'SDL2.dll', 'KERNEL32.dll')
        self.file('SDL2.dll');self.file('Qt6Core.dll');self.file('Qt6Network.dll')
        self.file('platforms/qwindows.dll', 'Qt6Core.dll');self.file('tls/qschannelbackend.dll', 'Qt6Network.dll')
    def test_complete_payload(self):
        self.payload();runtime.validate_runtime(self.root)
    def test_missing_imported_qt_is_rejected(self):
        self.payload();(self.root / 'Qt6Core.dll').unlink()
        with self.assertRaisesRegex(RuntimeError, 'Qt6Core.dll'): runtime.validate_runtime(self.root)
    def test_missing_network_does_not_bypass_tls_or_import_validation(self):
        self.payload();(self.root / 'Qt6Network.dll').unlink()
        with self.assertRaisesRegex(RuntimeError, 'Qt6Network.dll'): runtime.validate_runtime(self.root)
    def test_plugin_transitive_dependency_is_rejected(self):
        self.payload();self.file('imageformats/jpeg.dll', 'jpeg-runtime.dll')
        with self.assertRaisesRegex(RuntimeError, 'jpeg-runtime.dll'): runtime.validate_runtime(self.root)
    def test_delay_import_is_checked(self):
        self.payload();self.file('delay.dll', 'required-on-use.dll', delay=True)
        with self.assertRaisesRegex(RuntimeError, 'required-on-use.dll'): runtime.validate_runtime(self.root)
    def test_redistributable_is_not_assumed_installed_on_build_pc(self):
        self.payload();self.file('Qt6Core.dll', 'VCRUNTIME140.dll')
        with self.assertRaisesRegex(RuntimeError, 'VCRUNTIME140.dll'): runtime.validate_runtime(self.root)
    def test_dynamic_sdl3_dependency_is_checked(self):
        self.payload();path=self.root/'SDL2.dll';path.write_bytes(path.read_bytes()+b'SDL3.dll\0')
        with self.assertRaisesRegex(RuntimeError, 'SDL3.dll'):runtime.validate_runtime(self.root)
        self.file('SDL3.dll');runtime.validate_runtime(self.root)
    def test_wrong_architecture_is_rejected(self):
        self.payload();path=self.root/'SDL2.dll';data=bytearray(path.read_bytes());struct.pack_into('<H',data,132,0x14c);path.write_bytes(data)
        with self.assertRaisesRegex(RuntimeError,'x64'):runtime.validate_runtime(self.root)
    def test_truncated_import_directory_is_rejected(self):
        path=self.file('broken.dll','Qt6Core.dll');data=bytearray(path.read_bytes());struct.pack_into('<I',data,272,0xffffff00);path.write_bytes(data)
        with self.assertRaisesRegex(RuntimeError,'outside'):runtime.pe_imports(path)
    def test_api_set_and_case_insensitive_imports(self):
        self.payload();self.file('extra.dll','QT6CORE.DLL','api-ms-win-core-synch-l1-2-0.dll');runtime.validate_runtime(self.root)


if __name__ == '__main__': unittest.main()
