// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
use super::*;
use std::ffi::c_void;
use std::sync::Mutex;

#[test]
fn embedded_mappings_database_is_valid() {
    let text = std::str::from_utf8(MAPPINGS).expect("mappings must be UTF-8");
    let entries: Vec<_> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert!(entries.len() >= 500, "expected >= 500 Windows mappings, got {}", entries.len());
    for line in &entries {
        assert!(line.contains("platform:Windows"), "non-Windows mapping: {line}");
        let guid = line.split(',').next().unwrap_or("");
        assert!(
            guid == "xinput" || (guid.len() == 32 && guid.bytes().all(|b| b.is_ascii_hexdigit())),
            "invalid mapping guid: {guid}"
        );
    }
}

#[derive(Default)]
struct FakeBackend {
    pads: Arc<Mutex<Vec<(Listed, Reading)>>>,
    applied: Arc<Mutex<Vec<(u32, Feedback)>>>,
    calmed: Arc<Mutex<Vec<u32>>>,
    player_indices: Arc<Mutex<Vec<(u32, Option<usize>)>>>,
}
impl Backend for FakeBackend {
    fn poll(&mut self, open: bool) -> (Vec<Listed>, Vec<Reading>) {
        let guard = self.pads.lock().unwrap();
        let list = guard.iter().map(|(l, _)| l.clone()).collect();
        let readings = if open { guard.iter().map(|(_, r)| r.clone()).collect() } else { vec![] };
        (list, readings)
    }
    fn apply(&mut self, id: u32, feedback: Feedback) {
        self.applied.lock().unwrap().push((id, feedback));
    }
    fn calm(&mut self, id: u32) {
        self.calmed.lock().unwrap().push(id);
    }
    fn set_player_index(&mut self, id: u32, slot: Option<usize>) {
        self.player_indices.lock().unwrap().push((id, slot));
    }
}

#[test]
fn run_loop_routes_feedback_updates_slots_and_calms_on_blur() {
    let shared = Arc::new(Shared::default());
    let pads = Arc::new(Mutex::new(vec![(
        Listed {
            id: 9,
            guid: "030000004c050000e60c000000006800".into(),
            name: "Fake DualSense".into(),
            kind: PLAYSTATION,
            mapped: true,
            mapping: String::new(),
            custom: false,
            battery: Some(80),
            slot: None,
        },
        Reading {
            id: 9,
            info: Info { kind: PLAYSTATION, capabilities: RUMBLE | RGB_LED, buttons: 0xf3ff },
            state: State { buttons: 0x1000, ..Default::default() },
            ..Default::default()
        },
    )]));
    let applied = Arc::new(Mutex::new(vec![]));
    let calmed = Arc::new(Mutex::new(vec![]));
    let player_indices = Arc::new(Mutex::new(vec![]));

    let mut backend = FakeBackend {
        pads: pads.clone(),
        applied: applied.clone(),
        calmed: calmed.clone(),
        player_indices: player_indices.clone(),
    };
    let s = shared.clone();
    let handle = thread::spawn(move || run(&s, &mut backend));

    let pane = Arc::new(Surface::default());
    shared.router.lock().unwrap().aim(Some(&pane), Options::default());
    handle.thread().unpark();

    let deadline = Instant::now() + Duration::from_secs(2);
    while pane.input.lock().unwrap().is_empty() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(!pane.input.lock().unwrap().is_empty());
    assert_eq!(shared.list.lock().unwrap()[0].slot, Some(0));
    assert!(player_indices.lock().unwrap().contains(&(9, Some(0))));

    // Queue host rumble and LED; verify FakeBackend receives them.
    store(&mut pane.feedback.lock().unwrap(), 0, Feedback::Rumble(5000, 9000));
    store(&mut pane.feedback.lock().unwrap(), 0, Feedback::Led([1, 2, 3]));
    while applied.lock().unwrap().len() < 2 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    let got = applied.lock().unwrap().clone();
    assert!(got.contains(&(9, Feedback::Rumble(5000, 9000))));
    assert!(got.contains(&(9, Feedback::Led([1, 2, 3]))));

    // Focus loss calms the pad.
    shared.router.lock().unwrap().aim(None, Options::default());
    handle.thread().unpark();
    while calmed.lock().unwrap().is_empty() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(calmed.lock().unwrap().contains(&9));

    shared.stop.store(true, Ordering::Release);
    handle.thread().unpark();
    handle.join().unwrap();
}

// --- Real SDL3.dll virtual gamepad integration tests ---
#[cfg(windows)]
mod sdl3_windows_tests {
use super::*;

#[repr(C)]
struct VirtualTouchpadDesc {
    nfingers: u16,
    padding: [u16; 3],
}
#[repr(C)]
struct VirtualSensorDesc {
    ty: c_int,
    rate: f32,
}
#[repr(C)]
struct VirtualJoystickDesc {
    version: u32,
    ty: u16,
    padding: u16,
    vendor_id: u16,
    product_id: u16,
    naxes: u16,
    nbuttons: u16,
    nballs: u16,
    nhats: u16,
    ntouchpads: u16,
    nsensors: u16,
    padding2: [u16; 2],
    button_mask: u32,
    axis_mask: u32,
    name: *const std::ffi::c_char,
    touchpads: *const VirtualTouchpadDesc,
    sensors: *const VirtualSensorDesc,
    userdata: *mut c_void,
    update: Option<unsafe extern "C" fn(*mut c_void)>,
    set_player_index: Option<unsafe extern "C" fn(*mut c_void, c_int)>,
    rumble: Option<unsafe extern "C" fn(*mut c_void, u16, u16) -> bool>,
    rumble_triggers: Option<unsafe extern "C" fn(*mut c_void, u16, u16) -> bool>,
    set_led: Option<unsafe extern "C" fn(*mut c_void, u8, u8, u8) -> bool>,
    send_effect: Option<unsafe extern "C" fn(*mut c_void, *const c_void, c_int) -> bool>,
    set_sensors_enabled: Option<unsafe extern "C" fn(*mut c_void, bool) -> bool>,
    cleanup: Option<unsafe extern "C" fn(*mut c_void)>,
}

#[derive(Default)]
struct CallbackLog {
    player_index: Vec<c_int>,
    rumble: Vec<(u16, u16)>,
    trigger_rumble: Vec<(u16, u16)>,
    led: Vec<[u8; 3]>,
    effects: Vec<Vec<u8>>,
    sensors_enabled: Vec<bool>,
}
unsafe extern "C" fn cb_player_index(ud: *mut c_void, idx: c_int) {
    unsafe { (*(ud as *const Mutex<CallbackLog>)).lock().unwrap().player_index.push(idx) };
}
unsafe extern "C" fn cb_rumble(ud: *mut c_void, low: u16, high: u16) -> bool {
    unsafe { (*(ud as *const Mutex<CallbackLog>)).lock().unwrap().rumble.push((low, high)) };
    true
}
unsafe extern "C" fn cb_trigger_rumble(ud: *mut c_void, left: u16, right: u16) -> bool {
    unsafe { (*(ud as *const Mutex<CallbackLog>)).lock().unwrap().trigger_rumble.push((left, right)) };
    true
}
unsafe extern "C" fn cb_led(ud: *mut c_void, r: u8, g: u8, b: u8) -> bool {
    unsafe { (*(ud as *const Mutex<CallbackLog>)).lock().unwrap().led.push([r, g, b]) };
    true
}
unsafe extern "C" fn cb_effect(ud: *mut c_void, data: *const c_void, size: c_int) -> bool {
    let bytes = unsafe { std::slice::from_raw_parts(data as *const u8, size.max(0) as usize).to_vec() };
    unsafe { (*(ud as *const Mutex<CallbackLog>)).lock().unwrap().effects.push(bytes) };
    true
}
unsafe extern "C" fn cb_sensors(ud: *mut c_void, enabled: bool) -> bool {
    unsafe { (*(ud as *const Mutex<CallbackLog>)).lock().unwrap().sensors_enabled.push(enabled) };
    true
}

#[test]
fn real_sdl3_virtual_pads_input_sensors_touchpad_and_feedback() {
    assert_eq!(std::mem::size_of::<VirtualJoystickDesc>(), 136);
    let Some(mut sdl) = Sdl::open() else {
        assert!(
            std::env::var_os("MOONLIGHT_SDL").is_none(),
            "MOONLIGHT_SDL was set but SDL3.dll failed to load"
        );
        return;
    };

    // Load virtual-joystick test helpers from the already-loaded SDL3 module.
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    let module = unsafe {
        let name: Vec<u16> = "SDL3.dll\0".encode_utf16().collect();
        GetModuleHandleW(name.as_ptr())
    };
    assert!(!module.is_null());
    macro_rules! sym {
        ($name:literal, $ty:ty) => {
            unsafe {
                let p = GetProcAddress(module, concat!($name, "\0").as_ptr()).expect($name);
                std::mem::transmute::<unsafe extern "system" fn() -> isize, $ty>(p)
            }
        };
    }
    let attach: unsafe extern "C" fn(*const VirtualJoystickDesc) -> u32 =
        sym!("SDL_AttachVirtualJoystick", _);
    let detach: unsafe extern "C" fn(u32) -> bool = sym!("SDL_DetachVirtualJoystick", _);
    let get_js: unsafe extern "C" fn(u32) -> *mut c_void = sym!("SDL_GetJoystickFromID", _);
    let set_btn: unsafe extern "C" fn(*mut c_void, c_int, bool) -> bool =
        sym!("SDL_SetJoystickVirtualButton", _);
    let set_axis: unsafe extern "C" fn(*mut c_void, c_int, i16) -> bool =
        sym!("SDL_SetJoystickVirtualAxis", _);
    let set_tp: unsafe extern "C" fn(*mut c_void, c_int, c_int, bool, f32, f32, f32) -> bool =
        sym!("SDL_SetJoystickVirtualTouchpad", _);
    let send_sensor: unsafe extern "C" fn(*mut c_void, c_int, u64, *const f32, c_int) -> bool =
        sym!("SDL_SendJoystickVirtualSensorData", _);

    let ps5_log = Box::new(Mutex::new(CallbackLog::default()));
    let sw_log = Box::new(Mutex::new(CallbackLog::default()));
    let tp_desc = [VirtualTouchpadDesc { nfingers: 2, padding: [0; 3] }];
    let sensor_desc = [
        VirtualSensorDesc { ty: 1, rate: 100.0 },
        VirtualSensorDesc { ty: 2, rate: 100.0 },
    ];

    // Attach a virtual PS5 DualSense (VID 0x054c, PID 0x0ce6) and a Switch Pro (VID 0x057e, PID 0x2009).
    let ps5_desc = VirtualJoystickDesc {
        version: std::mem::size_of::<VirtualJoystickDesc>() as u32,
        ty: 1, // SDL_JOYSTICK_TYPE_GAMEPAD
        padding: 0,
        vendor_id: 0x054c,
        product_id: 0x0ce6,
        naxes: 6,
        nbuttons: 21,
        nballs: 0,
        nhats: 0,
        ntouchpads: 1,
        nsensors: 2,
        padding2: [0; 2],
        button_mask: (1u32 << 21) - 1,
        axis_mask: (1u32 << 6) - 1,
        name: c"Virtual DualSense".as_ptr(),
        touchpads: tp_desc.as_ptr(),
        sensors: sensor_desc.as_ptr(),
        userdata: (&*ps5_log as *const Mutex<CallbackLog>) as *mut c_void,
        update: None,
        set_player_index: Some(cb_player_index),
        rumble: Some(cb_rumble),
        rumble_triggers: Some(cb_trigger_rumble),
        set_led: Some(cb_led),
        send_effect: Some(cb_effect),
        set_sensors_enabled: Some(cb_sensors),
        cleanup: None,
    };
    let sw_desc = VirtualJoystickDesc {
        version: std::mem::size_of::<VirtualJoystickDesc>() as u32,
        ty: 1,
        padding: 0,
        vendor_id: 0x057e,
        product_id: 0x2009,
        naxes: 6,
        nbuttons: 16,
        nballs: 0,
        nhats: 0,
        ntouchpads: 0,
        nsensors: 0,
        padding2: [0; 2],
        button_mask: (1u32 << 16) - 1,
        axis_mask: (1u32 << 6) - 1,
        name: c"Virtual Switch Pro".as_ptr(),
        touchpads: std::ptr::null(),
        sensors: std::ptr::null(),
        userdata: (&*sw_log as *const Mutex<CallbackLog>) as *mut c_void,
        update: None,
        set_player_index: Some(cb_player_index),
        rumble: Some(cb_rumble),
        rumble_triggers: None,
        set_led: None,
        send_effect: None,
        set_sensors_enabled: None,
        cleanup: None,
    };

    let ps5_id = unsafe { attach(&ps5_desc) };
    let sw_id = unsafe { attach(&sw_desc) };
    assert_ne!(ps5_id, 0);
    assert_ne!(sw_id, 0);

    // Poll with open=true: both pads appear with the right kinds and capabilities, no duplicates.
    let (list, readings) = sdl.poll(true);
    let ps5_listed = list.iter().find(|p| p.id == ps5_id).expect("PS5 listed");
    let sw_listed = list.iter().find(|p| p.id == sw_id).expect("Switch listed");
    assert_eq!(ps5_listed.kind, PLAYSTATION);
    assert_eq!(sw_listed.kind, NINTENDO);
    assert_eq!(list.iter().filter(|p| p.id == ps5_id).count(), 1);

    let ps5_read = readings.iter().find(|r| r.id == ps5_id).expect("PS5 opened");
    let caps = ps5_read.info.capabilities;
    assert_ne!(caps & ANALOG_TRIGGERS, 0, "caps={caps:#x}");
    assert_ne!(caps & RUMBLE, 0, "caps={caps:#x}");
    assert_ne!(caps & TRIGGER_RUMBLE, 0, "caps={caps:#x}");
    assert_ne!(caps & TOUCHPAD, 0, "caps={caps:#x}");
    assert_ne!(caps & ACCEL, 0, "caps={caps:#x}");
    assert_ne!(caps & GYRO, 0, "caps={caps:#x}");
    assert_ne!(caps & RGB_LED, 0, "caps={caps:#x}");

    // Drive host -> pad feedback: player index, rumble, trigger rumble, LED, motion enable, DualSense adaptive trigger.
    sdl.set_player_index(ps5_id, Some(0));
    sdl.apply(ps5_id, Feedback::Rumble(0x4000, 0x8000));
    sdl.apply(ps5_id, Feedback::Triggers(0x1111, 0x2222));
    sdl.apply(ps5_id, Feedback::Led([12, 34, 56]));
    sdl.apply(ps5_id, Feedback::Motion(1, 100));
    sdl.apply(ps5_id, Feedback::Motion(2, 100));
    let mut trig = [0u8; 11];
    trig[0] = 2;
    trig[1] = 0x55;
    sdl.apply(ps5_id, Feedback::Adaptive(0x0c, trig, trig));
    sdl.apply(sw_id, Feedback::Rumble(0x2000, 0x3000));

    {
        let log = ps5_log.lock().unwrap();
        assert!(log.player_index.contains(&0));
        assert!(log.rumble.contains(&(0x4000, 0x8000)));
        assert!(log.trigger_rumble.contains(&(0x1111, 0x2222)));
        assert!(log.led.contains(&[12, 34, 56]));
        assert!(log.sensors_enabled.contains(&true));
        assert_eq!(log.effects.len(), 1);
        assert_eq!(log.effects[0].len(), 47);
        assert_eq!(log.effects[0][0], 0x0c);
        assert_eq!(log.effects[0][10], 2);
        assert_eq!(log.effects[0][21], 2);
        assert!(sw_log.lock().unwrap().rumble.contains(&(0x2000, 0x3000)));
    }

    // Drive pad -> host virtual inputs on PS5: button South (0), touchpad click (20), left stick up (-32768 -> +32767),
    // right trigger full (+32767 -> 255), touchpad finger 0, and accel + gyro (1.0 rad/s -> ~57.2958 deg/s).
    let js = unsafe { get_js(ps5_id) };
    assert!(!js.is_null());
    unsafe {
        assert!(set_btn(js, 0, true));
        assert!(set_btn(js, 20, true));
        assert!(set_axis(js, 0, 12345));
        assert!(set_axis(js, 1, -32768));
        assert!(set_axis(js, 5, 32767));
        assert!(set_tp(js, 0, 0, true, 0.3, 0.7, 0.9));
        let accel = [0.0f32, 9.81, 0.0];
        let gyro = [1.0f32, 0.0, -0.5];
        assert!(send_sensor(js, 1, 1_000_000, accel.as_ptr(), 3));
        assert!(send_sensor(js, 2, 1_000_000, gyro.as_ptr(), 3));
    }

    let (_, readings) = sdl.poll(true);
    let r = readings.iter().find(|r| r.id == ps5_id).unwrap();
    assert_eq!(r.state.buttons & (0x1000 | 0x100000), 0x1000 | 0x100000);
    assert_eq!(r.state.sticks[0], 12345);
    assert_eq!(r.state.sticks[1], 32767, "SDL Y-up must invert to positive GameStream Y");
    assert_eq!(r.state.triggers[1], 255);
    assert_eq!(r.touches[0][0], Some([0.3, 0.7, 0.9]));
    let accel = r.motion[0].expect("accel reading");
    assert!((accel[1] - 9.81).abs() < 0.01);
    let gyro = r.motion[1].expect("gyro reading");
    assert!((gyro[0] - 1.0f32.to_degrees()).abs() < 0.1);
    assert!((gyro[2] - (-0.5f32).to_degrees()).abs() < 0.1);

    // Calming stops rumble, trigger rumble, disables sensors, and sends adaptive trigger reset (effect 5).
    sdl.calm(ps5_id);
    {
        let log = ps5_log.lock().unwrap();
        assert_eq!(log.rumble.last(), Some(&(0, 0)));
        assert_eq!(log.trigger_rumble.last(), Some(&(0, 0)));
        assert_eq!(log.sensors_enabled.last(), Some(&false));
        assert_eq!(log.effects.len(), 2);
        assert_eq!(log.effects[1][10], 5);
        assert_eq!(log.effects[1][21], 5);
    }

    // Hot-unplug both virtual pads and verify SDL removes them cleanly.
    unsafe {
        assert!(detach(ps5_id));
        assert!(detach(sw_id));
    }
    let (list, readings) = sdl.poll(true);
    assert!(!list.iter().any(|p| p.id == ps5_id || p.id == sw_id));
    assert!(!readings.iter().any(|r| r.id == ps5_id || r.id == sw_id));

    // --- Live capture, custom per-GUID remapping, and reset to default ---
    let set_hat: unsafe extern "C" fn(*mut c_void, c_int, u8) -> bool =
        sym!("SDL_SetJoystickVirtualHat", _);
    let custom_desc = VirtualJoystickDesc {
        version: std::mem::size_of::<VirtualJoystickDesc>() as u32,
        ty: 1,
        padding: 0,
        vendor_id: 0x1234,
        product_id: 0x5678,
        naxes: 6,
        nbuttons: 12,
        nballs: 0,
        nhats: 1,
        ntouchpads: 0,
        nsensors: 0,
        padding2: [0; 2],
        button_mask: (1u32 << 12) - 1,
        axis_mask: (1u32 << 6) - 1,
        name: c"Virtual Custom Pad".as_ptr(),
        touchpads: std::ptr::null(),
        sensors: std::ptr::null(),
        userdata: std::ptr::null_mut(),
        update: None,
        set_player_index: None,
        rumble: None,
        rumble_triggers: None,
        set_led: None,
        send_effect: None,
        set_sensors_enabled: None,
        cleanup: None,
    };
    let cid = unsafe { attach(&custom_desc) };
    assert_ne!(cid, 0);
    let (list, _) = sdl.poll(false);
    let listed = list.iter().find(|p| p.id == cid).expect("custom pad listed");
    assert!(mappings::valid_guid(&listed.guid), "bad guid: {}", listed.guid);
    assert!(!listed.custom);
    let guid = listed.guid.clone();

    // 1) Capture a button press -> b5 (poll_capture closes the capture handle once done)
    sdl.start_capture(cid, "a").unwrap();
    let cjs = unsafe { get_js(cid) };
    assert!(!cjs.is_null());
    unsafe { assert!(set_btn(cjs, 5, true)) };
    let cap = sdl.poll_capture().expect("captured button");
    assert_eq!((cap.status.as_str(), cap.control.as_str(), cap.token.as_str()), ("captured", "a", "b5"));

    // 2) Capture a hat press -> h0.1
    sdl.start_capture(cid, "dpup").unwrap();
    let cjs = unsafe { get_js(cid) };
    unsafe { assert!(set_hat(cjs, 0, 1)) };
    let cap = sdl.poll_capture().expect("captured hat");
    assert_eq!((cap.status.as_str(), cap.control.as_str(), cap.token.as_str()), ("captured", "dpup", "h0.1"));

    // 3) Capture an axis deflection -> a2
    sdl.start_capture(cid, "leftx").unwrap();
    let cjs = unsafe { get_js(cid) };
    unsafe { assert!(set_axis(cjs, 2, 30000)) };
    let cap = sdl.poll_capture().expect("captured axis");
    assert_eq!((cap.status.as_str(), cap.control.as_str(), cap.token.as_str()), ("captured", "leftx", "a2"));

    // 4) Apply custom mapping for this GUID (mapping a:b5, b:b4) and verify b5 triggers A (0x1000).
    let custom_line = format!("{guid},Virtual Custom Pad,a:b5,b:b4,dpup:h0.1,leftx:a2,platform:Windows,");
    let mut user = BTreeMap::new();
    user.insert(guid.clone(), custom_line);
    sdl.reload_mappings(&user);

    let (list, _) = sdl.poll(true);
    let listed = list.iter().find(|p| p.id == cid).unwrap();
    assert!(listed.custom);
    assert!(listed.mapped);
    let cjs = unsafe { get_js(cid) };
    unsafe { assert!(set_btn(cjs, 5, true)) };
    let (_, readings) = sdl.poll(true);
    let r = readings.iter().find(|r| r.id == cid).unwrap();
    assert_eq!(r.state.buttons & 0x1000, 0x1000, "custom remapped b5 should trigger A");
    unsafe { assert!(set_btn(cjs, 5, false)) };

    // 5) Reset mapping back to default -> custom becomes false and b5 no longer triggers A.
    sdl.reload_mappings(&BTreeMap::new());
    let (list, _) = sdl.poll(true);
    let listed = list.iter().find(|p| p.id == cid).unwrap();
    assert!(!listed.custom);
    let cjs = unsafe { get_js(cid) };
    unsafe { assert!(set_btn(cjs, 5, true)) };
    let (_, readings) = sdl.poll(true);
    let r = readings.iter().find(|r| r.id == cid).unwrap();
    assert_eq!(r.state.buttons & 0x1000, 0, "after reset, b5 should no longer trigger A");

    unsafe { assert!(detach(cid)) };
}
}
