# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Create a test-only Sunshine source copy next to the status fixture.
Skip exactly one data fragment on a loopback session, leaving client code untouched.
No change to production launch, trust, encryption or frame counters."""
from pathlib import Path
import shutil,hashlib
base=Path(__file__).resolve().parents[1]/'target/status-fixture'
src=base/'host-rust'
out=base/'host-loss'
out.mkdir(exist_ok=True)
shutil.copytree(src/'src',out/'src',dirs_exist_ok=True)
shutil.copyfile(src/'Cargo.lock',out/'Cargo.lock')
# Keep stock currentgame semantics. Only the status fixture implements actual ID reporting.
stock=Path('C:/Users/taewon/orca/workspaces/Sunshine/rust-rewrite/host-rust/src')
for name,sha in [('main.rs','caf0357375fc92e88eda92d24290bee4abbd0307fafebb4ae6e45bfae2cb6075'),('launch.rs','9449ed5ee0cd3e76e128c9b77d1148a484692d1957fa7c50d151479d85be4bd2')]:
    assert hashlib.sha256((stock/name).read_bytes()).hexdigest()==sha
    shutil.copyfile(stock/name,out/'src'/name)
manifest=(src/'Cargo.toml').read_text(encoding='utf8')
(out/'Cargo.toml').write_text(manifest.replace('[package]','[package]\nautobins=false')+'\n[[bin]]\nname="sunshine-loss"\npath="src/main.rs"\n',encoding='utf8')
p=out/'src/packet.rs'
text=p.read_text(encoding='utf8')
anchor='                let result = if self.plain_video {'
assert text.count(anchor)==1
text=text.replace(anchor,'''                static DROPPED: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
                if within==1 && data_count>1 && block==0
                    && let Some(marker)=std::env::var_os("MOON151_DROP_ONCE")
                    && std::path::Path::new(&marker).is_file() && !DROPPED.swap(true,std::sync::atomic::Ordering::Relaxed) {
                    self.video=self.video.wrapping_add(1);
                    continue;
                }
'''+anchor)
p.write_text(text,encoding='utf8')



