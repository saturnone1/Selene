// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use moonlight_workspace::platform;
include!("../src/session.rs");
mod tests {
    use super::*;
    #[test]
    #[cfg_attr(not(debug_assertions), ignore = "IPC fixture disabled in production builds")]
    fn faults_and_recovery() {
        let exe = PathBuf::from(env!("CARGO_BIN_EXE_moonlight-workspace"));
        let mut s = Supervisor::default();
        let g = s.start("A", &exe).unwrap();
        let b = s.start("B", &exe).unwrap();
        s.reconcile(&["B".into()], true);
        assert!(s.accepts("A", g));
        for _ in 0..100 {
            s.poll();
            if s.ready("A") {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(s.ready("A"));
        s.workers.get_mut("A").unwrap().child.kill().unwrap();
        s.workers.get_mut("A").unwrap().child.wait().unwrap();
        s.poll();
        assert!(!s.accepts("A", g));
        assert!(s.accepts("B", b));
        let g = s.workers["A"].generation;
        s.workers.get_mut("A").unwrap().child.stdin.take();
        s.poll();
        assert!(!s.accepts("A", g));
        let g = s.workers["A"].generation;
        let w = s.workers.get_mut("A").unwrap();
        let now = Instant::now();
        w.sequence = 1;
        w.pending = Some(now);
        let input = w.child.stdin.as_mut().unwrap();
        writeln!(input, "drop").unwrap();
        writeln!(input, "{} 1", g - 1).unwrap();
        for _ in 0..200 {
            s.tick(now);
            if s.ignored_replies > 0 {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(s.ignored_replies, 1);
        assert!(!s.ready("A"));
        // Age only the stalled source. Its healthy peer may have a heartbeat in flight.
        s.workers.get_mut("A").unwrap().pending = Some(now - Duration::from_secs(4));
        s.tick(now);
        assert!(s.accepts("B", b));
        assert!(!s.accepts("A", g));
        assert_eq!(s.restarts, 3);
        s.reconcile(&["B".into()], false);
        s.poll();
        assert!(!s.running("A"));
        s.stop("B");
        s.poll();
        assert!(!s.running("B"));
    }
}

