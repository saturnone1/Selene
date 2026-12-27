// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::*;

fn pad(id: u32, kind: u8) -> Reading {
    Reading {
        id,
        info: Info {
            kind,
            capabilities: ANALOG_TRIGGERS | RUMBLE | TRIGGER_RUMBLE | TOUCHPAD | ACCEL | GYRO | BATTERY | RGB_LED,
            buttons: 0x003f_f3ff,
        },
        ..Default::default()
    }
}

#[test]
fn state_wire_encodes_standard_and_extended_buttons() {
    let state = State {
        buttons: 0x0031_1020, // back + A + paddle1 + touchpad + misc/share
        triggers: [120, 255],
        sticks: [-1234, 5678, 9000, -32767],
    };
    let wire = state.wire(2, 0x0007);
    assert_eq!(wire.len(), 26);
    assert_eq!(u16::from_le_bytes([wire[0], wire[1]]), 0x1a);
    assert_eq!(u16::from_le_bytes([wire[2], wire[3]]), 2);
    assert_eq!(u16::from_le_bytes([wire[4], wire[5]]), 0x0007);
    assert_eq!(u16::from_le_bytes([wire[6], wire[7]]), 0x14);
    assert_eq!(u16::from_le_bytes([wire[8], wire[9]]), 0x1020);
    assert_eq!([wire[10], wire[11]], [120, 255]);
    assert_eq!(i16::from_le_bytes([wire[12], wire[13]]), -1234);
    assert_eq!(i16::from_le_bytes([wire[14], wire[15]]), 5678);
    assert_eq!(i16::from_le_bytes([wire[16], wire[17]]), 9000);
    assert_eq!(i16::from_le_bytes([wire[18], wire[19]]), -32767);
    assert_eq!(u16::from_le_bytes([wire[20], wire[21]]), 0x9c);
    assert_eq!(u16::from_le_bytes([wire[22], wire[23]]), 0x0031);
    assert_eq!(u16::from_le_bytes([wire[24], wire[25]]), 0x55);

    // Swapping face buttons swaps A<->B (0x1000<->0x2000) and X<->Y (0x4000<->0x8000) only.
    let swapped = State { buttons: 0x0010_5011, ..Default::default() }.mapped(true);
    assert_eq!(swapped.buttons, 0x0010_a011);
    assert_eq!(swapped.mapped(true).buttons, 0x0010_5011);
}

#[test]
fn extra_wire_formats_match_sunshine_protocol() {
    let info = Info { kind: PLAYSTATION, capabilities: RUMBLE | TOUCHPAD | RGB_LED, buttons: 0x0010_f3ff };
    let (magic, chan, body, reliable) = Extra::Arrival(info).wire(3);
    assert_eq!((magic, chan, reliable), (0x55000004, 19, true));
    assert_eq!(body.len(), 8);
    assert_eq!(body[0], 3);
    assert_eq!(body[1], PLAYSTATION);
    assert_eq!(u16::from_le_bytes([body[2], body[3]]), RUMBLE | TOUCHPAD | RGB_LED);
    assert_eq!(u32::from_le_bytes([body[4], body[5], body[6], body[7]]), 0x0010_f3ff);

    let (magic, chan, body, reliable) =
        Extra::Touch { event: TOUCH_MOVE, pad: 1, finger: 2, at: [0.25, 0.75, 0.5] }.wire(1);
    assert_eq!((magic, chan, reliable), (0x55000005, 17, false));
    assert_eq!(body.len(), 20);
    assert_eq!(&body[..8], &[1, TOUCH_MOVE, 0, 1, 2, 0, 0, 0]);
    assert_eq!(f32::from_le_bytes(body[8..12].try_into().unwrap()), 0.25);
    assert_eq!(f32::from_le_bytes(body[12..16].try_into().unwrap()), 0.75);
    assert_eq!(f32::from_le_bytes(body[16..20].try_into().unwrap()), 0.5);

    let (_, _, _, reliable_down) =
        Extra::Touch { event: TOUCH_DOWN, pad: 0, finger: 0, at: [0.1, 0.2, 1.0] }.wire(0);
    assert!(reliable_down);

    let (magic, chan, body, reliable) = Extra::Motion { kind: 2, value: [1.5, -2.5, 3.0] }.wire(4);
    assert_eq!((magic, chan, reliable), (0x55000006, 36, false));
    assert_eq!(body.len(), 16);
    assert_eq!(&body[..4], &[4, 2, 0, 0]);
    assert_eq!(f32::from_le_bytes(body[4..8].try_into().unwrap()), 1.5);
    assert_eq!(f32::from_le_bytes(body[8..12].try_into().unwrap()), -2.5);
    assert_eq!(f32::from_le_bytes(body[12..16].try_into().unwrap()), 3.0);

    let (magic, chan, body, reliable) = Extra::Battery { state: 3, percent: 82 }.wire(2);
    assert_eq!((magic, chan, reliable), (0x55000007, 18, true));
    assert_eq!(body, vec![2, 3, 82, 0]);
}

#[test]
fn feedback_parse_and_store_coalescing() {
    let rumble = [0u8, 0, 0, 0, 1, 0, 0x34, 0x12, 0x78, 0x56];
    assert_eq!(Feedback::parse(0x010b, &rumble), Some((1, Feedback::Rumble(0x1234, 0x5678))));

    let triggers = [2u8, 0, 0x10, 0x20, 0x30, 0x40];
    assert_eq!(Feedback::parse(0x5500, &triggers), Some((2, Feedback::Triggers(0x2010, 0x4030))));

    let motion = [0u8, 0, 0x3c, 0x00, 2];
    assert_eq!(Feedback::parse(0x5501, &motion), Some((0, Feedback::Motion(2, 60))));

    let led = [3u8, 0, 10, 20, 30];
    assert_eq!(Feedback::parse(0x5502, &led), Some((3, Feedback::Led([10, 20, 30]))));

    let mut adaptive = vec![0u8, 0, 0x0c, 0x02, 0x06];
    adaptive.extend([1u8; 10]);
    adaptive.extend([2u8; 10]);
    let mut left = [1u8; 11];
    left[0] = 0x02;
    let mut right = [2u8; 11];
    right[0] = 0x06;
    assert_eq!(Feedback::parse(0x5503, &adaptive), Some((0, Feedback::Adaptive(0x0c, left, right))));
    assert_eq!(Feedback::parse(0x5503, &adaptive[..10]), None);
    assert_eq!(Feedback::parse(0x9999, &rumble), None);

    let mut q = vec![];
    store(&mut q, 0, Feedback::Rumble(100, 200));
    store(&mut q, 0, Feedback::Rumble(300, 400));
    store(&mut q, 0, Feedback::Motion(1, 60));
    store(&mut q, 0, Feedback::Motion(2, 100));
    store(&mut q, 0, Feedback::Motion(1, 0));
    store(&mut q, SLOTS as u16, Feedback::Rumble(1, 1)); // out of range ignored
    assert_eq!(
        q,
        vec![
            (0, Feedback::Rumble(300, 400)),
            (0, Feedback::Motion(2, 100)),
            (0, Feedback::Motion(1, 0)),
        ]
    );
}

#[test]
fn multi_pad_hot_plug_preserves_slots_and_releases_removed() {
    let surface = Arc::new(Surface::default());
    surface.host_features.store(HOST_CONTROLLER_TOUCH, Ordering::Release);
    let mut router = Router::default();
    let now = Instant::now();
    router.aim(Some(&surface), Options::default());

    let mut ps = pad(10, PLAYSTATION);
    ps.touches[0][0] = Some([0.5, 0.5, 1.0]);
    let mut sw = pad(20, NINTENDO);
    sw.state.buttons = 0x1000;
    let generic = pad(30, 0);

    router.route(&[ps.clone(), sw.clone(), generic.clone()], now);
    assert_eq!((router.seat(10), router.seat(20), router.seat(30)), (Some(0), Some(1), Some(2)));
    let events: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(events.iter().any(|e| matches!(e, Input::Extra(0, Extra::Arrival(i)) if i.kind == PLAYSTATION)));
    assert!(events.iter().any(|e| matches!(e, Input::Extra(1, Extra::Arrival(i)) if i.kind == NINTENDO)));
    assert!(events.iter().any(|e| matches!(e, Input::Extra(2, Extra::Arrival(i)) if i.kind == 0)));
    assert!(events.iter().any(|e| matches!(e, Input::Gamepad(1, 0x0007, s) if s.buttons == 0x1000)));

    // Remove Switch pad (slot 1): slot 1 is cleared with neutral state and updated mask 0x0005; others keep slots.
    router.route(&[ps.clone(), generic.clone()], now + Duration::from_millis(10));
    assert_eq!((router.seat(10), router.seat(20), router.seat(30)), (Some(0), None, Some(2)));
    let events: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(events.iter().any(|e| matches!(e, Input::Gamepad(1, 0x0005, s) if *s == State::default())));

    // Hot-plug a new Xbox pad: takes the freed slot 1 while PS stays 0 and generic stays 2.
    let xbox = pad(40, XBOX);
    router.route(&[ps, generic, xbox], now + Duration::from_millis(20));
    assert_eq!((router.seat(10), router.seat(40), router.seat(30)), (Some(0), Some(1), Some(2)));
    let events: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(events.iter().any(|e| matches!(e, Input::Extra(1, Extra::Arrival(i)) if i.kind == XBOX)));
}

#[test]
fn pane_switch_and_focus_loss_release_and_calm_pads() {
    let pane_a = Arc::new(Surface::default());
    let pane_b = Arc::new(Surface::default());
    pane_a.host_features.store(HOST_CONTROLLER_TOUCH, Ordering::Release);
    pane_b.host_features.store(HOST_CONTROLLER_TOUCH, Ordering::Release);

    // Pre-existing stale feedback on B must be discarded when aiming at B.
    store(&mut pane_b.feedback.lock().unwrap(), 0, Feedback::Rumble(999, 999));

    let mut router = Router::default();
    let now = Instant::now();
    router.aim(Some(&pane_a), Options::default());

    let mut p = pad(7, PLAYSTATION);
    p.state.buttons = 0x1000;
    p.touches[0][0] = Some([0.4, 0.6, 0.8]);
    router.route(&[p.clone()], now);
    pane_a.input.lock().unwrap().clear();

    // Host A sends rumble to slot 0.
    store(&mut pane_a.feedback.lock().unwrap(), 0, Feedback::Rumble(4000, 8000));
    let (quiet, asked) = router.requests();
    assert!(quiet.is_empty());
    assert_eq!(asked, vec![(7, Feedback::Rumble(4000, 8000))]);

    // Switch focus from pane A to pane B.
    router.aim(Some(&pane_b), Options::default());
    let a_release: Vec<_> = pane_a.input.lock().unwrap().drain(..).collect();
    assert!(a_release.iter().any(|e| matches!(e, Input::Extra(0, Extra::Touch { event: TOUCH_CANCEL_ALL, .. }))));
    assert!(a_release.iter().any(|e| matches!(e, Input::Gamepad(0, 0, s) if *s == State::default())));

    // Pad 7 must be calmed and pane B's stale feedback was cleared.
    let (quiet, asked) = router.requests();
    assert_eq!(quiet, vec![7]);
    assert!(asked.is_empty());

    // Input now goes only to pane B, never to pane A.
    router.route(&[p], now + Duration::from_millis(10));
    assert!(pane_a.input.lock().unwrap().is_empty());
    assert!(pane_b.input.lock().unwrap().iter().any(|e| matches!(e, Input::Gamepad(0, 1, s) if s.buttons == 0x1000)));

    // Focus loss releases pane B and calms pad 7.
    pane_b.input.lock().unwrap().clear();
    router.aim(None, Options::default());
    assert!(pane_b.input.lock().unwrap().iter().any(|e| matches!(e, Input::Gamepad(0, 0, s) if *s == State::default())));
    let (quiet, asked) = router.requests();
    assert_eq!(quiet, vec![7]);
    assert!(asked.is_empty());
}

#[test]
fn force_mode_keeps_slot_zero_and_replays_motion_on_takeover() {
    let surface = Arc::new(Surface::default());
    surface.host_features.store(HOST_CONTROLLER_TOUCH, Ordering::Release);
    let mut router = Router::default();
    let now = Instant::now();
    router.aim(Some(&surface), Options { force: true, ..Default::default() });

    // No physical pad yet, but slot 0 is connected.
    router.route(&[], now);
    assert!(surface.input.lock().unwrap().iter().any(|e| matches!(e, Input::Gamepad(0, 1, _))));
    surface.input.lock().unwrap().clear();

    // Host requests gyro at 50 Hz on slot 0 before a real pad arrives.
    store(&mut surface.feedback.lock().unwrap(), 0, Feedback::Motion(2, 50));
    let (_, asked) = router.requests();
    assert!(asked.is_empty());

    // Physical pad arrives and takes over slot 0 -> replays gyro request to the hardware pad!
    let mut p = pad(55, PLAYSTATION);
    p.state.buttons = 0x2000;
    router.route(&[p], now + Duration::from_millis(20));
    let (_, asked) = router.requests();
    assert_eq!(asked, vec![(55, Feedback::Motion(2, 50))]);
}

#[test]
fn touchpad_and_motion_require_host_feature_flag_and_rate_limit() {
    let surface = Arc::new(Surface::default());
    let mut router = Router::default();
    let t0 = Instant::now();
    router.aim(Some(&surface), Options::default());

    let mut p = pad(1, PLAYSTATION);
    p.battery = Some((3, 75));
    p.touches[0][0] = Some([0.2, 0.3, 0.9]);
    p.motion[1] = Some([10.0, 20.0, 30.0]);

    // Without HOST_CONTROLLER_TOUCH, battery is sent, but touch and motion are not.
    router.route(&[p.clone()], t0);
    let evs: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(evs.iter().any(|e| matches!(e, Input::Extra(0, Extra::Battery { state: 3, percent: 75 }))));
    assert!(!evs.iter().any(|e| matches!(e, Input::Extra(0, Extra::Touch { .. } | Extra::Motion { .. }))));

    // Enable host feature and request 50 Hz (20 ms) gyro.
    surface.host_features.store(HOST_CONTROLLER_TOUCH, Ordering::Release);
    store(&mut surface.feedback.lock().unwrap(), 0, Feedback::Motion(2, 50));
    let _ = router.requests();

    // First poll: TOUCH_DOWN and gyro report; battery unchanged so not repeated.
    router.route(&[p.clone()], t0 + Duration::from_millis(20));
    let evs: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(!evs.iter().any(|e| matches!(e, Input::Extra(_, Extra::Battery { .. }))));
    assert!(evs.iter().any(|e| matches!(e, Input::Extra(0, Extra::Touch { event: TOUCH_DOWN, pad: 0, finger: 0, .. }))));
    assert!(evs.iter().any(|e| matches!(e, Input::Extra(0, Extra::Motion { kind: 2, .. }))));

    // 5 ms later (too soon for 20 ms gyro period): touch moves, gyro is throttled.
    p.touches[0][0] = Some([0.25, 0.35, 0.9]);
    p.motion[1] = Some([15.0, 25.0, 35.0]);
    router.route(&[p.clone()], t0 + Duration::from_millis(25));
    let evs: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(evs.iter().any(|e| matches!(e, Input::Extra(0, Extra::Touch { event: TOUCH_MOVE, .. }))));
    assert!(!evs.iter().any(|e| matches!(e, Input::Extra(0, Extra::Motion { .. }))));

    // 20 ms after previous gyro report: touch lifts -> TOUCH_UP, new gyro sent.
    p.touches[0][0] = None;
    router.route(&[p], t0 + Duration::from_millis(40));
    let evs: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(evs.iter().any(|e| matches!(e, Input::Extra(0, Extra::Touch { event: TOUCH_UP, .. }))));
    assert!(evs.iter().any(|e| matches!(e, Input::Extra(0, Extra::Motion { kind: 2, value }) if *value == [15.0, 25.0, 35.0])));
}

#[test]
fn gamepad_mouse_mode_toggles_on_start_hold_and_releases_on_blur() {
    let surface = Arc::new(Surface::default());
    let mut router = Router::default();
    let t0 = Instant::now();
    router.aim(Some(&surface), Options { mouse: true, ..Default::default() });

    let mut p = pad(1, XBOX);
    p.state.buttons = START;
    router.route(&[p.clone()], t0);
    surface.input.lock().unwrap().clear();

    // Hold Start for 750 ms -> toggles into mouse mode and zeroes gamepad state.
    router.route(&[p.clone()], t0 + Duration::from_millis(750));
    let evs: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(evs.iter().any(|e| matches!(e, Input::Gamepad(0, 1, s) if *s == State::default())));

    // Press A + push left stick right -> emits left mouse down and mouse position move.
    p.state.buttons = 0x1000;
    p.state.sticks[0] = 16384;
    router.route(&[p], t0 + Duration::from_millis(770));
    let evs: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(evs.iter().any(|e| matches!(e, Input::Button(1, true))));
    assert!(evs.iter().any(|e| matches!(e, Input::Position(x, _) if *x > 640)));

    // Focus loss releases held emulated mouse button.
    router.aim(None, Options::default());
    let evs: Vec<_> = surface.input.lock().unwrap().drain(..).collect();
    assert!(evs.iter().any(|e| matches!(e, Input::Button(1, false))));
}
