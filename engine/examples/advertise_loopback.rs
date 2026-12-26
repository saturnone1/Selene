// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Isolated QA advertiser. Never included in bin or loaded by the bridge.
use mdns_sd::{ServiceDaemon,ServiceInfo,IfKind};
fn main(){
 let mdns=ServiceDaemon::new().unwrap();
 mdns.disable_interface(IfKind::All).unwrap();
 mdns.enable_interface(IfKind::LoopbackV4).unwrap();
 let mut info=ServiceInfo::new("_nvstream._tcp.local.","Moon151 Isolated","ml151.local.","127.0.0.1",42101,None).unwrap();
 info.set_interfaces(vec![IfKind::LoopbackV4]);
 mdns.register(info).unwrap();
 eprintln!("{:?}",mdns.status().unwrap().recv()); println!("Ready");
 let mut line=String::new();
 std::io::stdin().read_line(&mut line).unwrap();
 eprintln!("{:?}",mdns.get_metrics().unwrap().recv()); mdns.shutdown().unwrap().recv_timeout(std::time::Duration::from_secs(2)).unwrap();
}

