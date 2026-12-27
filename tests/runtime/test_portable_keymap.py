# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import importlib.util
from pathlib import Path
import unittest

_SPEC = importlib.util.spec_from_file_location(
    "hostos_keymap", Path(__file__).resolve().parents[2] / "ui/hostos/keymap.py"
)
keymap = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(keymap)


class PortableKeymapTests(unittest.TestCase):
    def test_linux_evdev_scancodes_are_layout_independent(self):
        # Qt on X11 and Wayland reports nativeScanCode = evdev + 8.
        # Even if qt_key were a non-Latin keysym, physical 'A' (evdev 30 -> scan 38) maps to VK_A (0x41).
        self.assertEqual(keymap.translate(0x1106, native_scan=30 + 8, platform="linux"), 0x41)
        self.assertEqual(keymap.translate(0, native_scan=42 + 8, platform="linux"), 0xA0)  # LShift
        self.assertEqual(keymap.translate(0, native_scan=54 + 8, platform="linux"), 0xA1)  # RShift
        self.assertEqual(keymap.translate(0, native_scan=29 + 8, platform="linux"), 0xA2)  # LCtrl
        self.assertEqual(keymap.translate(0, native_scan=97 + 8, platform="linux"), 0xA3)  # RCtrl
        self.assertEqual(keymap.translate(0, native_scan=59 + 8, platform="linux"), 0x70)  # F1
        self.assertEqual(keymap.translate(0, native_scan=88 + 8, platform="linux"), 0x7B)  # F12
        self.assertEqual(keymap.translate(0, native_scan=103 + 8, platform="linux"), 0x26)  # Up

    def test_macos_virtual_keys_and_synthetic_fallback(self):
        self.assertEqual(keymap.translate(0, native_scan=1, native_vk=0x00, platform="darwin"), 0x41)  # kVK_ANSI_A
        self.assertEqual(keymap.translate(0, native_vk=0x24, platform="darwin"), 0x0D)  # Return
        self.assertEqual(keymap.translate(0, native_vk=0x38, platform="darwin"), 0xA0)  # LShift
        self.assertEqual(keymap.translate(0, native_vk=0x3C, platform="darwin"), 0xA1)  # RShift
        # Synthetic Qt.Key_Return with native_vk=0 must not be misread as kVK_ANSI_A.
        self.assertEqual(keymap.translate(0x01000004, native_scan=0, native_vk=0, platform="darwin"), 0x0D)

    def test_qt_key_fallback_covers_letters_digits_function_and_navigation(self):
        self.assertEqual(keymap.translate(ord("A"), platform="linux"), 0x41)
        self.assertEqual(keymap.translate(ord("7"), platform="linux"), 0x37)
        self.assertEqual(keymap.translate(0x01000030, platform="linux"), 0x70)  # Key_F1
        self.assertEqual(keymap.translate(0x0100003B, platform="linux"), 0x7B)  # Key_F12
        self.assertEqual(keymap.translate(0x01000000, platform="linux"), 0x1B)  # Key_Escape
        self.assertEqual(keymap.translate(0x01000012, platform="linux"), 0x25)  # Key_Left


if __name__ == "__main__":
    unittest.main()
