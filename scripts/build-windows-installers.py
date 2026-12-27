# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Build offline MSI packages from the verified release payloads.

SELENE_ARCH selects x64 (default) or arm64.

Requires WiX 4.0.6 and UI/Firewall/Bal extensions under .build-tools. No network
requests are made by the generated installers. Runtime state is never harvested.
"""
from pathlib import Path
import argparse
import os
import re
import tempfile
import hashlib
import importlib.util
import json
import shutil
import subprocess
import sys
import uuid
import xml.etree.ElementTree as ET
import zipfile

REPO = Path(__file__).resolve().parents[1]
ROOT = REPO.parent
MOONLIGHT_DIR = REPO / 'dist'
spec = importlib.util.spec_from_file_location('ffmpeg_runtime', REPO / 'scripts/ffmpeg_runtime.py')
ffmpeg = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ffmpeg)
VERSION = ''
ARCH = ffmpeg.ARCH
CRT_DIR = RUNTIME_LICENSE_DIR = None
RUNTIME_DIRS = []
OUT = ROOT / 'dist/windows' / VERSION
STAGE = ROOT / '.build-tools/installer-stage' / VERSION
WIX = ROOT / '.build-tools/wix4/wix.exe'
WIX_EXTENSIONS = ROOT / '.build-tools/wix-ext'
NS = 'http://wixtoolset.org/schemas/v4/wxs'
UI = NS + '/ui'
FIRE = NS + '/firewall'
ET.register_namespace('', NS)
ET.register_namespace('ui', UI)
ET.register_namespace('fire', FIRE)


def add(parent, tag, **attrs):
    return ET.SubElement(parent, '{' + NS + '}' + tag, {k: str(v) for k, v in attrs.items()})


def copytree(source, target):
    shutil.copytree(source, target, dirs_exist_ok=True)


def portable_zip(payload, archive):
    """The installed files plus the marker that keeps settings and pairings in the folder (ui/portable.py)."""
    if (payload / 'data').exists():
        raise RuntimeError('The payload holds user data')
    scratch = archive.with_suffix('.partial')
    with zipfile.ZipFile(scratch, 'w', zipfile.ZIP_DEFLATED, compresslevel=6) as out:
        for file in sorted(payload.rglob('*')):
            if file.is_file():
                out.write(file, 'Selene/' + file.relative_to(payload).as_posix())
        out.writestr('Selene/portable.dat', 'Selene keeps its settings and pairings in the data folder while this file exists.\r\n')
        out.write(REPO / 'scripts/portable-readme.txt', 'Selene/PORTABLE.txt')
    scratch.replace(archive)


def runtime_validator():
    spec = importlib.util.spec_from_file_location('moonlight_runtime', REPO / 'scripts/validate-windows-runtime.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def crt_directory():
    if CRT_DIR or os.environ.get('MOONLIGHT_CRT_DIR'):
        folder = Path(CRT_DIR or os.environ['MOONLIGHT_CRT_DIR'])
        if not (folder / 'vcruntime140.dll').is_file():
            raise RuntimeError('The supplied --crt-dir must contain the VC++ CRT DLLs')
        return folder
    roots = []
    if value := os.environ.get('VCToolsRedistDir'):
        roots.append(Path(value))
    if value := os.environ.get('VSINSTALLDIR'):
        roots.append(Path(value) / 'VC/Redist/MSVC')
    where = shutil.which('vswhere')
    if not where and os.environ.get('ProgramFiles(x86)'):
        candidate = Path(os.environ['ProgramFiles(x86)']) / 'Microsoft Visual Studio/Installer/vswhere.exe'
        if candidate.is_file(): where = str(candidate)
    if where:
        result = subprocess.run([where, '-latest', '-products', '*', '-requires',
            'Microsoft.VisualStudio.Component.VC.Tools.' + ('ARM64' if ARCH == 'arm64' else 'x86.x64'), '-property', 'installationPath'], capture_output=True, text=True, check=True)
        roots.extend(Path(value) / 'VC/Redist/MSVC' for value in result.stdout.splitlines() if value.strip())
    for root in roots:
        candidates = list(root.glob(f'**/{ARCH}/Microsoft.VC*.CRT'))
        def version(path): return tuple(int(n) for n in re.findall(r'\d+', str(path.relative_to(root))))
        for folder in sorted(candidates, key=version, reverse=True):
            if (folder / 'vcruntime140.dll').is_file(): return folder
    raise RuntimeError('No VC++ redist found. Supply --crt-dir or use an MSVC developer environment')


def runtime_directories(product):
    folders = [Path(value) for value in RUNTIME_DIRS]
    if product == 'Moonlight': folders += [crt_directory()]
    else:
        cache = ROOT / 'Sunshine/cmake-build-offline/CMakeCache.txt'
        if cache.is_file():
            match = re.search(r'^CMAKE_CXX_COMPILER:(?:FILEPATH|STRING)=(.+)$', cache.read_text(), re.M)
            if match: folders.append(Path(match[1].strip()).parent)
    return folders


def complete_dependencies(product, payload):
    validator = runtime_validator()
    providers = {}
    for folder in runtime_directories(product):
        if folder.is_dir():
            for file in folder.glob('*.dll'): providers.setdefault(file.name.lower(), file)
    while True:
        missing = validator.missing_pe_dependencies(payload)
        copied = False
        for name in sorted({name for _, name in missing}):
            if file := providers.get(name.lower()):
                shutil.copy2(file, payload / file.name)
                copied = True
        if not copied: break


def validate_payload(product, payload):
    validator = runtime_validator()
    if product == 'Moonlight':
        ffmpeg.verify(payload)
        required = ['Selene.exe', 'moon151.dll', 'moon151-cli.exe', 'SDL3.dll', 'Main.qml', 'Shell.qml', 'Web.qml',
                    '_internal/PySide6/QtQuick.pyd', '_internal/PySide6/plugins/platforms/qwindows.dll']
        # Qt publishes no WebEngine for Windows on ARM.
        required.append('WebLink.qml' if ARCH == 'arm64' else '_internal/PySide6/QtWebEngineProcess.exe')
        for name in required:
            if not (payload / name).is_file() or not (payload / name).stat().st_size:
                raise RuntimeError(f'Missing workspace file: {name}')
        validator.validate_pe_dependencies(payload)
        return
    required = ['platforms/qwindows.dll', 'sunshine.exe', 'tools/sunshinesvc.exe', 'assets/web/index.html', 'Open-Sunshine-Settings.ps1']
    missing = [name for name in required if not (payload / name).is_file() or not (payload / name).stat().st_size]
    if missing: raise RuntimeError(f'{product} runtime payload is incomplete: ' + ', '.join(missing))
    validator.validate_pe_dependencies(payload)


def remove_stage(path):
    # Only disposable payload directories below the resolved staging root may
    # be deleted. Never follow a symlink outside the build workspace.
    resolved = path.resolve()
    if resolved == STAGE.resolve() or not resolved.is_relative_to(STAGE.resolve()):
        raise RuntimeError('Refusing to remove a directory outside the staging root')
    shutil.rmtree(path)


def stage(product):
    STAGE.mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix=product + '-', dir=STAGE))
    target = STAGE / product
    try:
        populate_payload(product, scratch)
        # Keep an earlier payload until the replacement passes validation.
        if target.exists(): remove_stage(target)
        scratch.replace(target)
        return target
    finally:
        if scratch.exists(): remove_stage(scratch)


def stage_workspace(source, target):
    # Keep profiles, screenshots and logs out of the installer.
    ffmpeg.stage(source, target)
    for name in ('_internal', 'assets'):
        copytree(source / name, target / name)
    for name in ('Selene.exe', 'moon151.dll', 'moon151-cli.exe', 'build-id.txt',
                 f'libcrypto-3-{ARCH}.dll', f'libssl-3-{ARCH}.dll', 'libopus-0.dll', 'SDL3.dll',
                 'Main.qml', 'Shell.qml', 'Web.qml', 'WebLink.qml', 'Default.cmd', 'Direct.cmd', 'Moonlight.cmd',
                 'Selene-cli.cmd'):
        shutil.copy2(source / name, target / name)
    for file in source.glob('LICENSE-*.txt'):
        shutil.copy2(file, target / file.name)
    shutil.copy2(source / '_internal/VCRUNTIME140.dll', target / 'VCRUNTIME140.dll')
    ffmpeg.verify(target)


def populate_payload(product, target):
    if product == 'Moonlight':
        stage_workspace(MOONLIGHT_DIR, target)
    else:
        source = ROOT / 'dist' / product
        for name in ['generic', 'iconengines', 'imageformats', 'networkinformation', 'platforms', 'styles', 'tls', 'assets']:
            if (source / name).is_dir():
                copytree(source / name, target / name)
        for file in source.glob('*.dll'):
            shutil.copy2(file, target / file.name)
        shutil.copy2(source / 'sunshine.exe', target / 'sunshine.exe')
        (target / 'tools').mkdir(exist_ok=True)
        shutil.copy2(source / 'tools/sunshinesvc.exe', target / 'tools/sunshinesvc.exe')
        (target / 'config').mkdir(exist_ok=True)
        shutil.copy2(ROOT / 'Sunshine/sunshine-offline.conf', target / 'config/sunshine.conf')
        shutil.copy2(ROOT / 'Sunshine/src_assets/windows/assets/apps.json', target / 'config/apps.json')
        shutil.copy2(ROOT / '.build-tools/Open-Sunshine-Settings.ps1', target / 'Open-Sunshine-Settings.ps1')
    legal = target / 'licenses'
    legal.mkdir(exist_ok=True)
    license_root = RUNTIME_LICENSE_DIR
    if license_root is None and product == 'Sunshine':
        license_root = next((folder.parent / 'share/licenses' for folder in runtime_directories(product) if (folder.parent / 'share/licenses').is_dir()), None)
    if license_root: copytree(Path(license_root), legal / 'runtime')
    # Preserve dependency license files, including Git submodules and vendor trees.
    repo = REPO if product == 'Moonlight' else ROOT / product
    for base, dirs, files in os.walk(repo):
        dirs[:] = [d for d in dirs if d not in {'.git', 'node_modules', '.venv', '.cache', '.staging', '.build-tools', 'target', 'dist', '.serena'} and not d.startswith(('build', 'cmake-build'))]
        for name in files:
            if name.lower().startswith(('license', 'copying', 'notice', 'copyright')):
                file = Path(base) / name
                if file.is_file() and file.stat().st_size < 2_000_000:
                    dest = legal / file.relative_to(repo)
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(file, dest)
    if product == 'Moonlight':
        copytree(REPO / 'licenses/third-party', legal / 'third-party')
        for name in ('THIRD_PARTY_NOTICES.md', 'engine/THIRD_PARTY_LICENSES.md'):
            shutil.copy2(REPO / name, legal)
        for file in target.glob('LICENSE-*.txt'):
            shutil.copy2(file, legal / file.name)
        for folder in (MOONLIGHT_DIR / 'licenses').glob('*'):
            if folder.is_dir():
                copytree(folder, legal / folder.name)
        extra = ROOT / '.build-tools/runtime-license-texts'
        if extra.exists():
            copytree(extra, legal / 'dependencies')
    (legal / 'BUILD.txt').write_text(
        f'{product if product == "Sunshine" else "Selene"} closed-network fork; package {VERSION}; Windows {ARCH}.\n'
        'Modified source and build scripts are distributed alongside the MSI packages.\n'
        'Qt and other dynamic libraries retain their respective licenses; see this directory.\n'
        'Microsoft Visual C++ runtime files are redistributed under the Visual Studio license.\n'
        'No virtual gamepad driver or driver license is included.\n', encoding='utf-8')
    complete_dependencies(product, target)
    validate_payload(product, target)


def wix():
    # The .NET assembly runs on the native runtime; wix.exe itself is x64 only.
    return ['dotnet', str(WIX)] if Path(WIX).suffix == '.dll' else [str(WIX)]


def build(product):
    payload = stage(product)
    wxs = ET.Element('{' + NS + '}Wix')
    sunshine = product == 'Sunshine'
    code = '85da8694-e619-4b24-b6eb-4b103d581aa0' if sunshine else '494d6128-a7e9-4db1-863c-1035026ff4bf'
    package = add(wxs, 'Package', Name='Sunshine Offline' if sunshine else 'Selene',
                  Manufacturer='Sunshine Community Fork' if sunshine else 'Selene', Version=VERSION, Language='1042',
                  UpgradeCode=code, Scope='perMachine', InstallerVersion='500', Codepage='65001')
    add(package, 'SummaryInformation', Description=('Sunshine' if sunshine else 'Selene') + f' offline {ARCH} installer', Codepage='949')
    add(package, 'MajorUpgrade', DowngradeErrorMessage='A newer package is installed.', Schedule='afterInstallInitialize', AllowSameVersionUpgrades='yes')
    add(package, 'MediaTemplate', EmbedCab='yes', CompressionLevel='medium')
    os_version = add(package, 'Property', Id='WINDOWS_MAJOR_VERSION')
    add(os_version, 'RegistrySearch', Id='FindWindowsVersion', Root='HKLM', Key=r'SOFTWARE\Microsoft\Windows NT\CurrentVersion', Name='CurrentMajorVersionNumber', Type='raw', Bitness='always64')
    add(package, 'Launch', Condition='Installed OR (VersionNT64 AND WINDOWS_MAJOR_VERSION)', Message='Windows 11 on ARM is required.' if ARCH == 'arm64' else 'Windows 10/11 x64 is required.')
    repo = ROOT / product if sunshine else REPO
    add(package, 'Icon', Id='AppIcon', SourceFile=str(repo / ('sunshine.ico' if sunshine else 'app/moonlight.ico')))
    add(package, 'Property', Id='ARPPRODUCTICON', Value='AppIcon')
    saved_directory = add(package, 'Property', Id='INSTALLFOLDER', Secure='yes')
    add(saved_directory, 'RegistrySearch', Id='FindInstallDirectory', Root='HKLM',
        Key='Software\\StreamingWorkspace\\' + product, Name='InstallDir', Type='raw', Bitness='always64')
    if sunshine:
        existing = add(package, 'Property', Id='EXISTING_SUNSHINE_SERVICE')
        add(existing, 'RegistrySearch', Id='FindService', Root='HKLM', Key=r'SYSTEM\CurrentControlSet\Services\SunshineService', Name='ImagePath', Type='raw', Bitness='always64')
        own = add(package, 'Property', Id='OWN_SUNSHINE_INSTALL')
        add(own, 'RegistrySearch', Id='FindOwnInstall', Root='HKLM', Key=r'Software\StreamingWorkspace\Sunshine', Name='InstallDir', Type='raw', Bitness='always64')
        add(package, 'Launch', Condition='Installed OR NOT EXISTING_SUNSHINE_SERVICE OR OWN_SUNSHINE_INSTALL',
            Message='Another Sunshine service is registered. Back up its configuration and remove its service registration before installing this package. See INSTALL-ko.txt.')
    programfiles = add(package, 'StandardDirectory', Id='ProgramFiles64Folder')
    install = add(programfiles, 'Directory', Id='INSTALLFOLDER', Name='Sunshine Offline' if sunshine else 'Selene')
    feature = add(package, 'Feature', Id='Main', Title=product if sunshine else 'Selene', Level='1')
    dirs = {'': install}
    def directory(rel):
        key = rel.as_posix()
        if key == '.':
            return install
        if key not in dirs:
            parent = directory(rel.parent)
            dirs[key] = add(parent, 'Directory', Id='D' + hashlib.sha256(key.encode()).hexdigest()[:24], Name=rel.name)
        return dirs[key]
    for file in sorted(payload.rglob('*')):
        if not file.is_file():
            continue
        if file.name == 'Sunshine Settings.url':
            continue
        relative = file.relative_to(payload)
        ident = 'C' + hashlib.sha256(relative.as_posix().encode()).hexdigest()[:24]
        attrs = {'Id': ident, 'Guid': str(uuid.uuid5(uuid.UUID(code), relative.as_posix())), 'Bitness': 'always64'}
        if relative.parts[0] == 'config':
            attrs.update(Permanent='yes', NeverOverwrite='yes')
        comp = add(directory(relative.parent), 'Component', **attrs)
        fid = 'F' + ident[1:]
        node = add(comp, 'File', Id=fid, Source=str(file), KeyPath='yes')
        if relative.as_posix() == 'tools/sunshinesvc.exe':
            add(comp, 'ServiceInstall', Id='SunshineInstallService', Name='SunshineService', DisplayName='Sunshine Service',
                Description='Remote desktop host with configurable pre-sign-in access.', Type='ownProcess', Start='auto',
                ErrorControl='normal', Account='LocalSystem', Vital='yes')
            add(comp, 'ServiceControl', Id='SunshineControlService', Name='SunshineService', Start='install', Stop='both', Remove='uninstall', Wait='yes')
        if relative.as_posix() == ('sunshine.exe' if sunshine else 'Selene.exe'):
            ET.SubElement(node, '{' + FIRE + '}FirewallException', {'Id': 'AppFirewall', 'Name': product + ' Workspace' if sunshine else 'Selene', 'Scope': 'any', 'IgnoreFailure': 'no'})
            mainid = fid
        add(feature, 'ComponentRef', Id=ident)
    shortcuts = add(install, 'Component', Id='Shortcuts', Guid=str(uuid.uuid5(uuid.UUID(code), 'shortcuts')), Bitness='always64')
    add(shortcuts, 'Shortcut', Id='StartMenuShortcut', Directory='ProgramMenuFolder', Name='Sunshine 설정' if sunshine else 'Selene',
        Target='[System64Folder]WindowsPowerShell\\v1.0\\powershell.exe' if sunshine else '[#' + mainid + ']', WorkingDirectory='INSTALLFOLDER',
        Arguments='-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "[INSTALLFOLDER]Open-Sunshine-Settings.ps1"' if sunshine else '--mode default --offline-start')
    add(shortcuts, 'RegistryValue', Root='HKLM', Key='Software\\StreamingWorkspace\\' + product, Name='InstallDir', Value='[INSTALLFOLDER]', Type='string', KeyPath='yes')
    add(feature, 'ComponentRef', Id='Shortcuts')
    rtf = STAGE / (product + '-license.rtf')
    text = (repo / 'LICENSE').read_text(encoding='utf-8')
    rtf.write_text('{\\rtf1\\ansi ' + text.replace('\\', '\\\\').replace('{', '\\{').replace('}', '\\}').replace('\n', '\\par\n') + '}', encoding='ascii', errors='replace')
    add(package, 'WixVariable', Id='WixUILicenseRtf', Value=str(rtf))
    ET.SubElement(package, '{' + UI + '}WixUI', {'Id': 'WixUI_InstallDir', 'InstallDirectory': 'INSTALLFOLDER'})
    source = STAGE / (product + '.wxs')
    ET.ElementTree(wxs).write(source, encoding='utf-8', xml_declaration=True)
    localization = STAGE / 'firewall-ko.wxl'
    localization.write_text('''<WixLocalization xmlns="http://wixtoolset.org/schemas/v4/wxl" Culture="ko-KR">
<String Id="WixSchedFirewallExceptionsInstall" Value="방화벽 규칙 설치 준비"/>
<String Id="WixSchedFirewallExceptionsUninstall" Value="방화벽 규칙 제거 준비"/>
<String Id="WixRollbackFirewallExceptionsInstall" Value="방화벽 설치 되돌리기"/>
<String Id="WixExecFirewallExceptionsInstall" Value="방화벽 규칙 설치"/>
<String Id="WixRollbackFirewallExceptionsUninstall" Value="방화벽 제거 되돌리기"/>
<String Id="WixExecFirewallExceptionsUninstall" Value="방화벽 규칙 제거"/>
<String Id="msierrFirewallCannotConnect" Value="Windows 방화벽 서비스에 연결할 수 없습니다."/>
</WixLocalization>''', encoding='utf-8')
    OUT.mkdir(parents=True, exist_ok=True)
    extensions = WIX_EXTENSIONS
    # Internal keys (registry, stage folders, UpgradeCode) keep the product id; only the file names use the new name.
    label = product if sunshine else 'Selene'
    msi = OUT / f'{label}-{VERSION}-windows-{ARCH}.msi'
    subprocess.run([*wix(), 'build', str(source), '-arch', ARCH, '-culture', 'ko-KR', '-loc', str(localization),
                    '-cc', str(ROOT / '.build-tools/installer-cab-cache' / product),
                    '-ext', str(extensions / 'wixtoolset.ui.wixext/wixext4/WixToolset.UI.wixext.dll'),
                    '-ext', str(extensions / 'wixtoolset.firewall.wixext/wixext4/WixToolset.Firewall.wixext.dll'),
                    # The setup file shares this base name, so keep its debug file from replacing the MSI one.
                    '-pdb', str(OUT / f'{label}-{VERSION}-windows-{ARCH}-msi.wixpdb'), '-o', str(msi)], check=True)
    if not sunshine:
        subprocess.run(['powershell.exe', '-NoProfile', '-File', str(REPO / 'scripts/Test-MoonlightMsi.ps1'),
                        str(msi)], check=True)
        bundle = STAGE / 'Selene.wxs'
        root = ET.Element('{' + NS + '}Wix')
        setup = add(root, 'Bundle', Name='Selene', Manufacturer='Selene', Version=VERSION,
                    UpgradeCode='9d449832-3565-4844-9ffe-d83f0bf8b40d', IconSourceFile=repo / 'app/moonlight.ico')
        ba = add(setup, 'BootstrapperApplication')
        ET.SubElement(ba, '{' + NS + '/bal}WixStandardBootstrapperApplication',
                      {'Theme': 'rtfLicense', 'LicenseFile': str(rtf)})
        add(add(setup, 'Chain'), 'MsiPackage', SourceFile=msi, Compressed='yes', Vital='yes')
        ET.ElementTree(root).write(bundle, encoding='utf-8', xml_declaration=True)
        subprocess.run([*wix(), 'build', str(bundle), '-arch', ARCH,
                        '-ext', str(extensions / 'wixtoolset.bal.wixext/wixext4/WixToolset.Bal.wixext.dll'),
                        '-o', str(OUT / f'Selene-{VERSION}-windows-{ARCH}.exe')], check=True)
    if not sunshine:
        portable_zip(payload, OUT / f'Selene-{VERSION}-windows-{ARCH}-portable.zip')
    manifest = {f.relative_to(payload).as_posix(): hashlib.sha256(f.read_bytes()).hexdigest() for f in payload.rglob('*') if f.is_file() and f.name != 'Sunshine Settings.url'}
    (OUT / (label + '-payload.json')).write_text(json.dumps(manifest, indent=2), encoding='utf-8')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('version', help='MSI major.minor.build version')
    parser.add_argument('products', nargs='*', choices=['Moonlight', 'Sunshine'])
    parser.add_argument('--workspace-root', type=Path, default=ROOT)
    parser.add_argument('--wix', type=Path)
    parser.add_argument('--crt-dir', type=Path)
    parser.add_argument('--wix-extensions', type=Path)
    parser.add_argument('--moonlight-dir', type=Path, default=MOONLIGHT_DIR,
                        help='PyInstaller release folder (default: repository dist)')
    parser.add_argument('--runtime-dir', action='append', type=Path, default=[])
    parser.add_argument('--runtime-license-dir', type=Path)
    args = parser.parse_args()
    if not re.fullmatch(r'\d+\.\d+\.\d+', args.version) or any(value > maximum for value, maximum in zip(map(int, args.version.split('.')), (255, 255, 65535))):
        parser.error('Version must be major.minor.build within MSI version limits')
    MOONLIGHT_DIR = args.moonlight_dir.resolve()
    ROOT = args.workspace_root.resolve()
    WIX = args.wix or ROOT / '.build-tools/wix4/wix.exe'
    WIX_EXTENSIONS = args.wix_extensions or ROOT / '.build-tools/wix-ext'
    VERSION = args.version
    OUT = ROOT / 'dist/windows' / VERSION
    STAGE = ROOT / '.build-tools/installer-stage' / VERSION
    CRT_DIR = args.crt_dir
    RUNTIME_DIRS, RUNTIME_LICENSE_DIR = args.runtime_dir, args.runtime_license_dir
    for product in args.products or ['Moonlight', 'Sunshine']: build(product)
