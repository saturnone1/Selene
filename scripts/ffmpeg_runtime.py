# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Stage the FFmpeg 9.1 x64 runtime: moonlight-qt-deps v27 DLLs plus a pinned static ffmpeg.exe."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

FILES = json.loads(Path(__file__).with_name('ffmpeg-9.1-x64.json').read_text())


def verify(directory):
    for name, expected in FILES.items():
        path = directory / name
        if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != expected:
            raise RuntimeError(f'Missing or mismatched FFmpeg 9.1 runtime file: {path}')


def stage(source, target, no_replace=False):
    verify(source)
    if no_replace:
        for name, expected in FILES.items():
            path = target / name
            if path.exists() and hashlib.sha256(path.read_bytes()).hexdigest() != expected:
                raise RuntimeError(f'Conflicting FFmpeg dependency: {path}')
    for name in FILES:
        if (source / name).resolve() != (target / name).resolve():
            shutil.copy2(source / name, target / name)
    verify(target)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    parser.add_argument('--source', type=Path)
    parser.add_argument('--no-replace', action='store_true')
    args = parser.parse_args()
    if args.source:
        stage(args.source, args.directory, args.no_replace)
    else:
        verify(args.directory)
