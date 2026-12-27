# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Explicit plain text clipboard transfers through Qt. Same contract as plain_clipboard.py:
never log text and never replace clipboard data that is newer than the request."""
from PySide6.QtGui import QGuiApplication

_changes = 0


def _count():
    global _changes
    _changes += 1


def validate(text):
    if "\x00" in text or len(text.encode("utf8")) > 65536:
        raise ValueError("Invalid or oversized text")
    return text


def sequence():
    """A number that changes with the clipboard contents."""
    global _changes
    if not _changes:
        QGuiApplication.clipboard().dataChanged.connect(_count)
        _changes = 1
    return _changes


def _plain():
    data = QGuiApplication.clipboard().mimeData()
    # Desktop toolkits add their own names (UTF8_STRING, TIMESTAMP...) without a slash.
    if data and any("/" in kind and not kind.startswith("text/plain") for kind in data.formats()):
        raise ValueError("Only plain text clipboard formats are supported")
    return data


def read(_window):
    data = _plain()
    text = data.text() if data and data.hasText() else ""
    if not text:
        raise ValueError("Missing or oversized Unicode text")
    return validate(text)


def publish(_window, expected, text):
    validate(text)
    _plain()
    if not expected or sequence() != expected:
        raise ValueError("Local clipboard changed. Received text discarded.")
    QGuiApplication.clipboard().setText(text)
