# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Check the Selene display name, the fork notices and that internal identifiers stay unchanged."""
from pathlib import Path
import hashlib
import importlib.util
import unittest

ROOT = Path(__file__).resolve().parents[2]


def text(path):
    return (ROOT / path).read_text(encoding='utf-8')


class DisplayNameTests(unittest.TestCase):
    def test_multi_session_ui_uses_new_name(self):
        qml = text('ui/Main.qml')
        self.assertIn('text:"Selene"', qml)
        self.assertIn('property:"title";value:"Selene"', qml)
        self.assertIn('view.setTitle("Selene")', text('ui/main.py'))
        self.assertNotIn('title:"Moonlight"', qml)
        self.assertNotIn('Moonlight 창', qml + text('ui/assets/en.json'))
        self.assertIn('setApplicationDisplayName("Selene")', text('ui/main.py'))

    def test_storage_and_upgrade_identifiers_stay(self):
        main = text('ui/main.py')
        self.assertIn('setApplicationName("Moonlight")', main)
        self.assertIn('"Moonlight151/workspace.json"', main)
        self.assertIn('"Moonlight-Relay-v1"', text('ui/sharing.py'))
        installer = text('scripts/build-windows-installers.py')
        self.assertIn('494d6128-a7e9-4db1-863c-1035026ff4bf', installer)
        self.assertIn('9d449832-3565-4844-9ffe-d83f0bf8b40d', installer)
        self.assertEqual(installer.count(r"Key='Software\\StreamingWorkspace\\' + product"), 2)
        self.assertIn('$Version Moonlight ', text('scripts/build-selene.ps1'))

    def test_packages_and_file_details_use_new_name(self):
        self.assertIn("label = product if sunshine else 'Selene'", text('scripts/build-windows-installers.py'))
        self.assertIn('--version-file', text('Build.ps1'))
        spec = importlib.util.spec_from_file_location('version_info', ROOT / 'scripts/version_info.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        details = module.resource(text('app/version.txt'))
        for name in ("'ProductName', 'Selene'", "'FileDescription', 'Selene'", "'OriginalFilename', 'Selene.exe'"):
            self.assertIn(name, details)
        self.assertRaises(ValueError, module.resource, '6.2')

    def test_icon_files_exist_and_are_selene_artwork(self):
        self.assertIn('<svg', text('branding/selene/selene.svg'))
        self.assertTrue((ROOT / 'branding/selene/selene-512.png').read_bytes().startswith(b'\x89PNG'))
        self.assertTrue((ROOT / 'app/moonlight.ico').read_bytes().startswith(b'\x00\x00\x01\x00'))


class NoticeTests(unittest.TestCase):
    def test_license_is_gpl3_and_unmodified_header(self):
        self.assertIn('GNU GENERAL PUBLIC LICENSE', text('LICENSE')[:200])
        self.assertIn('Version 3, 29 June 2007', text('LICENSE')[:300])

    def test_readmes_start_with_unofficial_fork_notice_and_link(self):
        for name in ('README.md', 'README.ko.md'):
            head = text(name)[:1500]
            self.assertIn('https://github.com/moonlight-stream/moonlight-qt', head, name)
            self.assertIn('Selene', head, name)
        self.assertIn('unofficial fork', text('README.md')[:1500])
        self.assertIn('비공식 fork', text('README.ko.md')[:1500])

    def test_notice_keeps_gpl_modification_and_source_offer(self):
        notice = text('NOTICE')
        for phrase in ('not affiliated', 'GPL-3.0-only', 'Modifications:', 'Corresponding source'):
            self.assertIn(phrase, notice)

    def test_third_party_texts_present(self):
        for name in ('THIRD_PARTY_NOTICES.md', 'engine/THIRD_PARTY_LICENSES.md'):
            self.assertTrue(text(name).strip(), name)
        self.assertTrue(list((ROOT / 'licenses/third-party').glob('*')))

    def test_screenshots_are_png_files(self):
        for name in ('studio', 'split', 'menu', 'devices', 'layout', 'layout-edit', 'add-web'):
            for suffix in ('', '-en'):
                data = (ROOT / f'docs/images/selene-{name}{suffix}.png').read_bytes()
                self.assertTrue(data.startswith(b'\x89PNG'), name)
                self.assertGreater(len(data), 10000, name)
        for name in ():
            data = (ROOT / f'docs/images/{name}.png').read_bytes()
            self.assertTrue(data.startswith(b'\x89PNG'), name)
            self.assertGreater(len(data), 10000, name)

    def test_new_workspace_sources_have_spdx_header(self):
        for path in ('ui/main.py', 'ui/Main.qml', 'engine/src/lib.rs'):
            self.assertIn('SPDX-License-Identifier: GPL-3.0-only', text(path)[:200], path)
        self.assertIn('license = "GPL-3.0-only"', text('engine/Cargo.toml'))


if __name__ == '__main__':
    unittest.main()
