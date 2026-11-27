"""Exercise fresh staging and portable dependency resolution without building/installing MSI."""
from pathlib import Path
import importlib.util
import os
import shutil
import tempfile
import unittest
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
