# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Exercise fresh staging and portable dependency resolution without building/installing MSI."""
from pathlib import Path
import importlib.util
import hashlib
import os
import shutil
import tempfile
import unittest
import zipfile
from unittest import mock
from test_windows_runtime import pe, runtime

spec = importlib.util.spec_from_file_location('installer', Path(__file__).resolve().parents[2] / 'scripts/build-windows-installers.py')
installer = importlib.util.module_from_spec(spec);spec.loader.exec_module(installer)


class StagingTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup);self.root=Path(self.temp.name)
        self.stage=self.root/'stage';self.source=self.root/'source';self.source.mkdir()
        patch=mock.patch.object(installer,'STAGE',self.stage);patch.start();self.addCleanup(patch.stop)
    def populate(self, product, target):
        shutil.copytree(self.source,target,dirs_exist_ok=True)
    def test_workspace_rejects_missing_or_modified_decoder_before_replacing_stage(self):
        previous = self.stage / 'Moonlight'
        previous.mkdir(parents=True)
        marker = previous / 'previous'
        marker.touch()
        files = installer.ffmpeg.FILES
        hashes = {name: hashlib.sha256(name.encode()).hexdigest() for name in files}
        for name in files:
            (self.source / name).write_bytes(name.encode())
        with mock.patch.object(installer, 'MOONLIGHT_DIR', self.source), \
             mock.patch.object(installer.ffmpeg, 'FILES', hashes):
            for name in files:
                path = self.source / name
                path.unlink()
                with self.subTest(name=name), self.assertRaisesRegex(RuntimeError, name):
                    installer.stage('Moonlight')
                path.write_bytes(name.encode())
            (self.source / 'ffmpeg.exe').write_bytes(b'corrupt')
            with self.assertRaisesRegex(RuntimeError, 'ffmpeg.exe'):
                installer.stage('Moonlight')
        self.assertTrue(marker.exists())

    def test_workspace_validates_frozen_modules_and_collects_licenses(self):
        source = self.source
        (source / 'assets').mkdir()
        qt = source / '_internal/PySide6'
        qt.mkdir(parents=True)
        (qt / 'QtCore.pyd').write_bytes(pe('Qt6Core.dll', 'python313.dll'))
        (qt / 'Qt6Core.dll').write_bytes(pe())
        (qt / 'QtQuick.pyd').write_bytes(pe())
        (qt / 'QtWebEngineProcess.exe').write_bytes(pe())
        (qt / 'plugins/platforms').mkdir(parents=True)
        (qt / 'plugins/platforms/qwindows.dll').write_bytes(pe())
        (source / '_internal/python313.dll').write_bytes(pe())
        (source / '_internal/VCRUNTIME140.dll').write_bytes(pe())
        for name in ('Selene.exe', 'moon151.dll', 'moon151-cli.exe', 'build-id.txt',
                     'libcrypto-3-x64.dll', 'libssl-3-x64.dll', 'libopus-0.dll', 'SDL3.dll',
                     'Main.qml', 'Shell.qml', 'Web.qml', 'WebLink.qml', 'Default.cmd', 'Direct.cmd',
                     'Moonlight.cmd', 'Selene-cli.cmd', 'LICENSE-Opus.txt', 'ffmpeg.exe'):
            (source / name).write_bytes(pe())
        with mock.patch.object(installer, 'ROOT', self.root), \
             mock.patch.object(installer, 'MOONLIGHT_DIR', source), \
             mock.patch.object(installer, 'CRT_DIR', source / '_internal'), \
             mock.patch.object(installer.ffmpeg, 'FILES', {'ffmpeg.exe': hashlib.sha256(pe()).hexdigest()}), \
             mock.patch.dict(os.environ, {'QTDIR': str(self.root / 'legacy')}):
            payload = installer.stage('Moonlight')
            for name in ('Selene.exe', 'licenses/BUILD.txt', 'licenses/LICENSE', 'licenses/LICENSE-Opus.txt',
                         'licenses/third-party/Qt-LGPL-3.0.txt', 'licenses/THIRD_PARTY_LICENSES.md'):
                self.assertTrue((payload / name).is_file(), name)
            (qt / 'Qt6Core.dll').unlink()
            with self.assertRaisesRegex(RuntimeError, 'Qt6Core.dll'):
                installer.stage('Moonlight')
            self.assertTrue((payload / '_internal/PySide6/Qt6Core.dll').is_file())

    def test_portable_archive_holds_payload_marker_and_warning_but_no_user_data(self):
        (self.source / 'assets').mkdir()
        (self.source / 'Selene.exe').write_bytes(b'program')
        (self.source / 'assets/font.ttf').write_bytes(b'font')
        archive = self.root / 'Selene-1.0.0-windows-x64-portable.zip'
        installer.portable_zip(self.source, archive)
        with zipfile.ZipFile(archive) as z:
            self.assertEqual(sorted(z.namelist()), ['Selene/PORTABLE.txt', 'Selene/Selene.exe', 'Selene/assets/font.ttf',
                                                    'Selene/portable.dat'])
            self.assertIn('data', z.read('Selene/PORTABLE.txt').decode('utf-8-sig'))
        (self.source / 'data').mkdir()
        with self.assertRaisesRegex(RuntimeError, 'user data'):
            installer.portable_zip(self.source, archive)

    def test_decoder_staging_rejects_conflicting_qt_library(self):
        self.stage.mkdir()
        dll = 'avcodec-63.dll'
        (self.source / dll).write_bytes(b'expected')
        (self.stage / dll).write_bytes(b'other')
        with mock.patch.object(installer.ffmpeg, 'FILES', {dll: hashlib.sha256(b'expected').hexdigest()}):
            with self.assertRaisesRegex(RuntimeError, 'Conflicting'):
                installer.ffmpeg.stage(self.source, self.stage, no_replace=True)
        self.assertEqual((self.stage / dll).read_bytes(), b'other')

    def test_removed_file_is_not_reharvested_on_same_version_rebuild(self):
        (self.source/'obsolete.dll').write_bytes(pe());(self.source/'retained.dll').write_bytes(pe())
        with mock.patch.object(installer,'populate_payload',side_effect=self.populate):
            installer.stage('Moonlight');(self.source/'obsolete.dll').unlink();target=installer.stage('Moonlight')
        self.assertFalse((target/'obsolete.dll').exists());self.assertTrue((target/'retained.dll').exists())
        self.assertEqual([p.name for p in self.stage.iterdir()],['Moonlight'])
    def test_invalid_replacement_preserves_last_valid_payload(self):
        (self.source/'valid.dll').write_bytes(pe())
        with mock.patch.object(installer,'populate_payload',side_effect=self.populate): target=installer.stage('Moonlight')
        def invalid(product,scratch):
            (scratch/'bad.dll').write_bytes(b'bad');raise RuntimeError('invalid runtime')
        with mock.patch.object(installer,'populate_payload',side_effect=invalid):
            with self.assertRaisesRegex(RuntimeError,'invalid'):installer.stage('Moonlight')
        self.assertTrue((target/'valid.dll').exists());self.assertFalse((target/'bad.dll').exists())
        self.assertEqual(len(list(self.stage.iterdir())),1)
    def test_cleanup_rejects_outside_path(self):
        with self.assertRaisesRegex(RuntimeError,'outside'):installer.remove_stage(self.root)
        self.assertTrue(self.source.is_dir())
    def test_transitive_dependencies_are_resolved_from_selected_toolchain(self):
        payload=self.root/'payload';provider=self.root/'provider';payload.mkdir();provider.mkdir()
        (payload/'app.exe').write_bytes(pe('vendor-a.dll'))
        (provider/'vendor-a.dll').write_bytes(pe('vendor-b.dll'))
        (provider/'vendor-b.dll').write_bytes(pe('KERNEL32.dll'))
        with mock.patch.object(installer,'runtime_validator',return_value=runtime),mock.patch.object(installer,'runtime_directories',return_value=[provider]):
            installer.complete_dependencies('Moonlight',payload)
        runtime.validate_pe_dependencies(payload);self.assertTrue((payload/'vendor-b.dll').exists())
    def test_unavailable_explicit_crt_directory_is_an_error(self):
        with mock.patch.object(installer,'CRT_DIR',self.root/'absent'):
            with self.assertRaisesRegex(RuntimeError,'CRT'):installer.crt_directory()
    def test_crt_discovery_is_independent_of_vs_edition_and_version(self):
        redist=self.root/'toolchain'
        for version in ('1.2.3','9.8.7'):
            folder=redist/version/'x64/Microsoft.VC999.CRT';folder.mkdir(parents=True);(folder/'vcruntime140.dll').write_bytes(pe())
        with mock.patch.object(installer,'CRT_DIR',None),mock.patch.dict(os.environ,{'VCToolsRedistDir':str(redist)},clear=True):
            self.assertEqual(installer.crt_directory(),redist/'9.8.7/x64/Microsoft.VC999.CRT')


if __name__ == '__main__':unittest.main()
