# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Build-only fixture source. Report the actual running ID for the authenticated owner.
No changes to original Sunshine, pairing, launch, cancel or process lifecycle."""
import shutil,hashlib
from pathlib import Path
base=Path(__file__).resolve().parents[1]
src=Path('C:/Users/taewon/orca/workspaces/Sunshine/rust-rewrite')
dest=base/'target/status-fixture'
dest.mkdir(exist_ok=True)
for rel in ['host-rust/src','host-rust/Cargo.toml','host-rust/Cargo.lock','LICENSE','NOTICE','src_assets/common/assets/web/configs/config_tabs.json','src_assets/common/assets/web/public/assets/locale','src_assets/common/assets/web/public/images/logo-sunshine-45.png']:
    target=dest/rel
    target.parent.mkdir(exist_ok=True,parents=True)
    if (src/rel).is_dir():shutil.copytree(src/rel,target,dirs_exist_ok=True)
    else:shutil.copyfile(src/rel,target)
def edit(name,pairs):
    p=dest/'host-rust/src'/name
    text=p.read_text(encoding='utf8')
    print(name,'original',hashlib.sha256(p.read_bytes()).hexdigest())
    for old,new in pairs:
        assert text.count(old)==1,old
        text=text.replace(old,new)
    p.write_text(text,encoding='utf8')
    print(name,'test-only',hashlib.sha256(p.read_bytes()).hexdigest())
edit('launch.rs',[('struct Session {','struct Session {\n    app_id:u32,'),
    ('self.sessions.push(Session {','self.sessions.push(Session {\n            app_id,'),
    ('    pub fn active_count(','''    pub fn current_for_owner(&mut self, owner:[u8;32])->u32{
        self.reap();
        let mut live=self.sessions.iter().filter(|s| s.owner==owner);
        match (live.next(),live.next()){(Some(s),None)=>s.app_id,_=>0}
    }
    pub fn active_count(''')])
edit('main.rs',[('let mask = support.mask();','let mask = support.mask();\n            let current=owner.map(|id|state.lock().unwrap().launches.current_for_owner(id)).unwrap_or(0);'),
    ('<currentgame>0</currentgame>','<currentgame>{current}</currentgame>')])

edit('main.rs',[('fn main() -> io::Result<()> {','''fn main() -> io::Result<()> {
    // Fail closed before any clipboard operations, child processes or UI creation.
    if let Ok(expected)=env::var("MOON151_PRIVATE_STATION") {
        #[link(name="user32")]
        unsafe extern "system"{
            fn GetProcessWindowStation()->*mut std::ffi::c_void;
            fn GetUserObjectInformationW(h:*mut std::ffi::c_void, index:i32, buf:*mut u16, len:u32, size:*mut u32)->i32;
        }
        let mut name=[0u16;256];
        let mut bytes=0;
        let ok=unsafe{GetUserObjectInformationW(GetProcessWindowStation(),2,name.as_mut_ptr(),512,&mut bytes)};
        let end=name.iter().position(|c|*c==0).unwrap_or(0);
        if ok==0 || !expected.starts_with("Moon151Private") || String::from_utf16_lossy(&name[..end])!=expected {
            return Err(io::Error::other("test host requires private window station"))
        }
    }''')])

