# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Run isolated WorkspaceWindow tests against a locally built release app.

Run from an MSVC developer shell. Supply the Qt installation and any runtime
DLL directories; paths are not tied to the original development machine.
"""
from pathlib import Path
import argparse
import os
import re
import subprocess

repo = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--qt-dir', type=Path, default=os.environ.get('QTDIR'))
parser.add_argument('--build-dir', type=Path, default=repo / 'build/offline-release/app')
parser.add_argument('--output-dir', type=Path, default=repo / 'build/workspace-window-tests')
parser.add_argument('--runtime-dir', type=Path, action='append', default=[])
args, test_args = parser.parse_known_args()
if not args.qt_dir:
    parser.error('Supply --qt-dir or set QTDIR to the matching Qt MSVC installation')
qt = Path(args.qt_dir).resolve()
build = args.build_dir.resolve()
out = args.output_dir.resolve()
out.mkdir(parents=True, exist_ok=True)
makefile = re.sub(r'\\\r?\n[ \t]*', ' ', (build / 'Makefile.Release').read_text())
variables = dict(re.findall(r'^([A-Z_]+)\s*=\s*(.*)$', makefile, re.MULTILINE))
source = Path(__file__).with_name('tst_workspacewindow.cpp')
moc = out / 'tst_workspacewindow.moc'
subprocess.run([str(qt / 'bin/moc.exe'), str(source), '-o', str(moc)], check=True, cwd=build)
obj = out / 'tst_workspacewindow.obj'
quote = lambda path: '"' + str(path) + '"'
compile_rsp = out / 'compile.rsp'
compile_rsp.write_text(' '.join([
    re.sub(r'/Fd\S+', '', variables['CXXFLAGS'].replace('$(DEFINES)', '')),
    variables['DEFINES'], variables['INCPATH'],
    '-I' + quote(qt / 'include/QtTest'), '-I' + quote(out), '-DQT_TESTLIB_LIB',
    '-c', quote(source), '/Fo' + quote(obj), '/Fd' + quote(out / 'tests.pdb'),
]), encoding='utf-8')
subprocess.run(['cl', '@' + str(compile_rsp)], cwd=build, check=True)
objects = re.sub(r'(?<!\S)release\\main\.obj(?!\S)', '', variables['OBJECTS'])
exe = out / 'workspace-window-tests.exe'
link_rsp = out / 'link.rsp'
link_rsp.write_text(' '.join([
    '/NOLOGO /SUBSYSTEM:CONSOLE /INCREMENTAL:NO /OUT:' + quote(exe),
    quote(obj), objects, variables['LIBS'], quote(qt / 'lib/Qt6Test.lib'),
]), encoding='utf-8')
subprocess.run(['link', '@' + str(link_rsp)], cwd=build, check=True)
environment = os.environ.copy()
runtime_dirs = [qt / 'bin', *[path.resolve() for path in args.runtime_dir]]
environment['PATH'] = ';'.join(map(str, runtime_dirs)) + ';' + environment['PATH']
environment['MOONLIGHT_UI_TEST_ARTIFACTS'] = str(out)
subprocess.run([str(exe), *test_args, '-v1', '-o', '-,txt', '-o', str(out / 'results.xml') + ',xml'],
               cwd=out, env=environment, check=True, timeout=60)
