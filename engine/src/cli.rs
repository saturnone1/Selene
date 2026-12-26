// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! Headless diagnostics only. All interactive modes belong to the Qt entry.
use moonlight_workspace::{control, discovery};
use std::path::PathBuf;
// Keep the original error. An XML rejection cannot establish why the host refused.
fn diagnostic(op: &str, reason: String) -> String {
    if op != "--pair" {
        return reason;
    }
    let next = match reason.as_str() {
        "host proof rejected" | "pairing stage rejected" | "GameStream request rejected"
        | "HTTP request rejected" => {
            "Pairing did not complete. Check the intended host and its pairing requests. If the host is unexpected, stop. Cancel your previous pending request there or wait for the host to clear it. When the host is ready, run --pair manually with the same identity directory. Use private stdin and approve only the new matching request on the host."
        }
        "host already has approved trust" => {
            "Use --applist with the same address and identity directory to check the saved pairing."
        }
        "expected four PIN digits" | "supply the PIN through private stdin" => {
            "Provide four PIN digits through private stdin only, never as a command argument."
        }
        _ => return reason,
    };
    format!("{reason}\n{next}")
}

fn run() -> Result<(), String> {
    let mut a = std::env::args_os().skip(1);
    let op = a
        .next()
        .and_then(|v| v.into_string().ok())
        .ok_or("Expected a command")?;
    if op == "--probe-local" && a.len() == 1 {
        let port = a
            .next()
            .and_then(|x| x.to_str()?.parse().ok())
            .ok_or("Expected port")?;
        println!("{}", discovery::probe(port)?);
        return Ok(());
    }
    if op == "--fixture-worker" && a.len() == 0 && cfg!(debug_assertions) {
        moonlight_workspace::session::fixture();
        return Ok(());
    }
    let count = match op.as_str() {
        "--pair" | "--applist" => 2,
        "--describe-app" => 3,
        "--capture-app" => 4,
        _ => return Err("Unsupported diagnostic command".into()),
    };
    if a.len() != count {
        return Err("Invalid argument count".into());
    }
    let addr = a
        .next()
        .and_then(|x| x.to_str()?.parse().ok())
        .ok_or("Expected IP:port")?;
    let identity = PathBuf::from(a.next().unwrap());
    let app = if count > 2 {
        Some(
            a.next()
                .and_then(|x| x.to_str()?.parse::<u32>().ok())
                .filter(|x| *x > 0)
                .ok_or("Invalid app ID")?,
        )
    } else {
        None
    };
    let capture = a.next().map(PathBuf::from);
    control::command(op == "--pair", addr, &identity, app, capture.as_deref())
        .map_err(|e| diagnostic(&op, e.to_string()))
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manual_retry_is_scoped_to_pairing() {
        for reason in ["GameStream request rejected","host proof rejected","pairing stage rejected","HTTP request rejected"] {
            let msg = diagnostic("--pair",reason.into());
            assert_eq!(msg.lines().next(),Some(reason));
            assert!(msg.contains("manually") && msg.contains("same identity") && msg.contains("private stdin"));
            assert!(!msg.contains("wrong PIN") && !msg.contains("seconds"));
            assert_eq!(diagnostic("--applist",reason.into()),reason);
        }
        assert_eq!(diagnostic("--pair","timeout".into()),"timeout");
        assert!(diagnostic("--pair","host already has approved trust".into()).contains("--applist"));
    }
}
