// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Read-only discovery probe for a loopback interoperability fixture.
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    time::Duration,
};
pub fn probe(port: u16) -> Result<String, String> {
    server_info(SocketAddr::from(([127, 0, 0, 1], port)))?;
    Ok("PASS loopback serverinfo XML".into())
}
pub fn server_info(address: SocketAddr) -> Result<String, String> {
    server_info_once(address, Duration::from_secs(3))
}
pub fn probe_ready(
    address: SocketAddr,
    timeout: Duration,
    retry_delay: Duration,
) -> Result<String, String> {
    match server_info_once(address, timeout) {
        Err(e) if e == "HTTP 503" => {
            std::thread::sleep(retry_delay);
            server_info_once(address, timeout)
        }
        result => result,
    }
}
fn server_info_once(address: SocketAddr, timeout: Duration) -> Result<String, String> {
    let mut socket = TcpStream::connect_timeout(&address, timeout).map_err(|e| e.to_string())?;
    socket
        .set_read_timeout(Some(timeout))
        .map_err(|e| e.to_string())?;
    socket
        .set_write_timeout(Some(timeout))
        .map_err(|e| e.to_string())?;
    write!(
        socket,
        "GET /serverinfo HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|e| e.to_string())?;
    let mut data = vec![];
    socket
        .take(65537)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() > 65536 {
        return Err("response too large".into());
    }
    let (headers, body) = std::str::from_utf8(&data)
        .map_err(|e| e.to_string())?
        .split_once("\r\n\r\n")
        .ok_or("no HTTP body")?;
    let status = headers
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("invalid");
    if status != "200" {
        return Err(format!("HTTP {status}"));
    }
    let xml = roxmltree::Document::parse(body).map_err(|e| e.to_string())?;
    let root = xml.root_element();
    if !root.has_tag_name("root") || root.attribute("status_code") != Some("200") {
        return Err("serverinfo failure".into());
    }
    for key in ["uniqueid", "hostname", "PairStatus"] {
        if !root
            .children()
            .any(|n| n.has_tag_name(key) && n.text().is_some_and(|t| !t.is_empty()))
        {
            return Err(format!("missing {key}"));
        }
    }
    Ok(body.to_string())
}

// DNS-SD over multicast. A single deadline bounds resolution of all hosts.
pub fn lan_hosts(timeout: Duration, retries: u32) -> Result<Vec<(String, SocketAddr)>, String> {
    discover(timeout, retries, false)
}
pub fn discover(
    timeout: Duration,
    retries: u32,
    loopback_only: bool,
) -> Result<Vec<(String, SocketAddr)>, String> {
    use mdns_sd::{DaemonStatus, IfKind, ScopedIp, ServiceDaemon, ServiceEvent};
    use std::{collections::BTreeMap, time::Instant};
    const TY: &str = "_nvstream._tcp.local.";
    let mdns = ServiceDaemon::new().map_err(|e| format!("mDNS startup: {e}"))?;
    let scan = || -> Result<_, String> {
        if loopback_only {
            mdns.disable_interface(IfKind::All)
                .map_err(|e| e.to_string())?;
            mdns.enable_interface(IfKind::LoopbackV4)
                .map_err(|e| e.to_string())?;
        }
        let status = mdns
            .status()
            .map_err(|e| e.to_string())?
            .recv_timeout(timeout)
            .map_err(|e| e.to_string())?;
        if !matches!(status,DaemonStatus::Running(ref state) if !state.enabled_intfs().is_empty()) {
            return Err("No available multicast interface".into());
        }
        let mut services = BTreeMap::new();
        let deadline = Instant::now() + timeout;
        // DNS-SD resolves PTR, SRV and address records together and repeats unanswered
        // questions. Retry an incomplete browse only, within the same deadline.
        let attempts = (1 + retries.min(30)).min((timeout.as_millis() / 1000).max(1) as u32);
        for attempt in 0..attempts {
            let queue = mdns.browse(TY).map_err(|e| format!("mDNS browse: {e}"))?;
            let mut end = Instant::now()
                + deadline.saturating_duration_since(Instant::now()) / (attempts - attempt);
            while Instant::now() < end {
                let Ok(event) = queue.recv_timeout(end.saturating_duration_since(Instant::now()))
                else {
                    break;
                };
                match event {
                    ServiceEvent::ServiceResolved(info) => {
                        let full = info.get_fullname();
                        if info.get_port() == 0
                            || !full
                                .to_ascii_lowercase()
                                .ends_with("._nvstream._tcp.local.")
                            || !info
                                .get_hostname()
                                .to_ascii_lowercase()
                                .ends_with(".local.")
                        {
                            continue;
                        }
                        let name = full[..full.len() - TY.len() - 1].to_owned();
                        let mut entries = vec![];
                        for address in info.get_addresses().iter().take(16) {
                            let ip = address.to_ip_addr();
                            if ip.is_unspecified()
                                || ip.is_multicast()
                                || loopback_only != ip.is_loopback()
                            {
                                continue;
                            }
                            let mut addr = SocketAddr::new(ip, info.get_port());
                            if let (SocketAddr::V6(v6), ScopedIp::V6(scoped)) = (&mut addr, address)
                                && v6.ip().is_unicast_link_local()
                            {
                                v6.set_scope_id(scoped.scope_id().index)
                            }
                            entries.push((addr, name.clone()));
                        }
                        if !entries.is_empty() && services.len() < 128 {
                            services.insert(full.to_owned(), entries);
                            end = deadline;
                        }
                    }
                    ServiceEvent::ServiceRemoved(_, full) => {
                        services.remove(&full);
                    }
                    _ => {}
                }
            }
            mdns.stop_browse(TY).map_err(|e| e.to_string())?;
            if Instant::now() >= deadline || !services.is_empty() {
                break;
            }
        }
        let distinct: BTreeMap<_, _> = services.into_values().flatten().collect();
        Ok(distinct.into_iter().map(|(a, n)| (n, a)).collect())
    };
    let result = scan();
    let stopped = mdns.shutdown().map_err(|e| e.to_string())?;
    stopped
        .recv_timeout(Duration::from_secs(1))
        .map_err(|e| format!("mDNS shutdown: {e}"))?;
    result
}

#[cfg(test)]
mod retry_tests {
    use super::*;
    #[test]
    fn service_unavailable_waits_then_rechecks_the_same_loopback_host() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let host = std::thread::spawn(move || {
            let mut times = Vec::new();
            for status in [503, 200] {
                let (mut socket, _) = listener.accept().unwrap();
                let mut reader = std::io::BufReader::new(&mut socket);
                use std::io::BufRead;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" || line.is_empty() {
                        break;
                    }
                }
                times.push(std::time::Instant::now());
                write!(socket,"HTTP/1.1 {status} Test\r\nConnection: close\r\n\r\n<root status_code=\"200\"><uniqueid>test</uniqueid><hostname>fixture</hostname><PairStatus>0</PairStatus></root>").unwrap();
            }
            times[1] - times[0]
        });
        assert!(
            probe_ready(addr, Duration::from_secs(1), Duration::from_millis(60))
                .unwrap()
                .contains("fixture")
        );
        assert!(host.join().unwrap() >= Duration::from_millis(55));
    }
}
