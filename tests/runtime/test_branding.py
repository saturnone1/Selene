# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Check the Selene display name, the fork notices and that internal identifiers stay unchanged."""
from pathlib import Path
import hashlib
import unittest

ROOT = Path(__file__).resolve().parents[2]


def text(path):
    return (ROOT / path).read_text(encoding='utf-8')


class DisplayNameTests(unittest.TestCase):
    def test_application_display_name_is_set_without_changing_application_name(self):
        main = text('app/main.cpp')
        self.assertIn('setApplicationDisplayName("Selene")', main)
        self.assertIn('QCoreApplication::setApplicationName("Moonlight")', main)

    def test_multi_session_ui_uses_new_name(self):
        qml = text('ui/Main.qml')
        self.assertIn('text:"Selene"', qml)
        self.assertIn('property:"title";value:"Moonlight"', qml)
        self.assertIn('view.setTitle("Moonlight")', text('ui/main.py'))
        self.assertIn('setApplicationName("Moonlight")', text('ui/main.py'))

    def test_workspace_window_uses_new_name(self):
        self.assertIn('tr("Selene · 작업 공간")', text('app/workspace/workspacewindow.cpp'))
        self.assertIn('new QLabel("Selene")', text('app/workspace/workspaceui.cpp'))

    def test_korean_translations_use_new_name_but_keep_upstream_tool_names(self):
        ts = text('app/languages/qml_ko.ts')
        translations = [line for line in ts.splitlines() if '<translation' in line]
        self.assertTrue(any('Selene' in line for line in translations))
        for line in translations:
            if 'Moonlight' in line:
                self.assertTrue('Internet Hosting Tool' in line or '도움말' in line, line)

    def test_internal_identifiers_are_unchanged(self):
        pro = text('app/app.pro')
        self.assertIn('TARGET = Moonlight', pro)
        self.assertIn('QMAKE_TARGET_PRODUCT = Selene', pro)
        self.assertIn('com.moonlight_stream.Moonlight', text('app/deploy/linux/com.moonlight_stream.Moonlight.desktop') + text('app/main.cpp'))
        wix = text('wix/Moonlight/Product.wxs')
        self.assertIn('Moonlight.exe', wix)
        self.assertIn('Software\\Moonlight Game Streaming Project', wix)

    def test_icon_files_exist_and_are_selene_artwork(self):
        svg = text('branding/selene/selene.svg')
        self.assertEqual(svg, text('app/res/moonlight.svg'))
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
        for path in (ROOT / 'app/workspace').iterdir():
            if path.suffix in ('.cpp', '.h'):
                self.assertIn('SPDX-License-Identifier: GPL-3.0-only', path.read_text(encoding='utf-8')[:200], path.name)
        self.assertIn('license = "GPL-3.0-only"', text('engine/Cargo.toml'))


if __name__ == '__main__':
    unittest.main()
