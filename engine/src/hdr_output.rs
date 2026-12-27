// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! HDR display state, plus the output plan, DXGI metadata and device probe of a stand-alone HDR10
//! swap chain.
//!
//! `display_of` drives the workspace window: Qt Quick owns its swap chain, and `ui/hdr.py` switches
//! that to scRGB. `plan` and `probe` describe a separate HDR10 swap chain and are diagnostics only.
use crate::hdr::Metadata;

/// One monitor as reported by DXGI `IDXGIOutput6::GetDesc1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayHdr {
    /// Windows advanced color is on: the output color space is HDR10 (G2084, P2020).
    pub active: bool,
    pub max_nits: f32,
    pub min_nits: f32,
    pub max_full_frame_nits: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fallback {
    NotRequested,
    HostSdr,
    NoPresentSupport,
    DisplayNotHdr,
}

/// `DXGI_HDR_METADATA_HDR10` in its native units: primaries 0.00002, minimum 0.0001 nit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hdr10Metadata {
    pub red: [u16; 2],
    pub green: [u16; 2],
    pub blue: [u16; 2],
    pub white: [u16; 2],
    pub max_mastering: u32,
    pub min_mastering: u32,
    pub max_content: u16,
    pub max_frame_average: u16,
}

impl Hdr10Metadata {
    /// BT.2020 / D65 / 1000 nit defaults when the host sends no mastering data.
    pub fn bt2020_default() -> Self {
        Self {
            red: [35400, 14600],
            green: [8500, 39850],
            blue: [6550, 2300],
            white: [15635, 16450],
            max_mastering: 1000,
            min_mastering: 1,
            max_content: 1000,
            max_frame_average: 400,
        }
    }
    /// Host order is red, green, blue, as in `SS_HDR_METADATA`.
    pub fn from_host(m: Option<&Metadata>) -> Self {
        let Some(m) = m else {
            return Self::bt2020_default();
        };
        let d = Self::bt2020_default();
        let pair = |v: (u16, u16), dv: [u16; 2]| {
            if v == (0, 0) { dv } else { [v.0, v.1] }
        };
        Self {
            red: pair(m.primaries[0], d.red),
            green: pair(m.primaries[1], d.green),
            blue: pair(m.primaries[2], d.blue),
            white: pair(m.white_point, d.white),
            max_mastering: if m.max_display_luminance == 0 {
                d.max_mastering
            } else {
                m.max_display_luminance.into()
            },
            min_mastering: m.min_display_luminance.into(),
            max_content: m.max_content_light,
            max_frame_average: m.max_frame_average_light,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// `R10G10B10A2_UNORM` flip-model swap chain, `RGB_FULL_G2084_NONE_P2020`, metadata set.
    Hdr10(Hdr10Metadata),
    /// Keep the BGRA8 tone-mapped GDI path.
    ToneMapSdr(Fallback),
}

/// Decide the output for one pane. HDR10 only when every link is proven; any gap keeps SDR.
pub fn plan(
    negotiated_hdr: bool,
    host_hdr_on: bool,
    present_supported: bool,
    display: Option<&DisplayHdr>,
    metadata: Option<&Metadata>,
) -> Plan {
    if !negotiated_hdr {
        return Plan::ToneMapSdr(Fallback::NotRequested);
    }
    if !host_hdr_on {
        return Plan::ToneMapSdr(Fallback::HostSdr);
    }
    if !present_supported {
        return Plan::ToneMapSdr(Fallback::NoPresentSupport);
    }
    match display {
        Some(d) if d.active => Plan::Hdr10(Hdr10Metadata::from_host(metadata)),
        _ => Plan::ToneMapSdr(Fallback::DisplayNotHdr),
    }
}

/// Result of exercising the real DXGI path against a hidden, never-shown window.
#[derive(Clone, Debug, Default)]
pub struct ProbeReport {
    pub device: bool,
    pub flip_10bit_swapchain: bool,
    pub pq_present_supported: bool,
    pub color_space_set: bool,
    pub metadata_set: bool,
    pub frame_uploaded_and_presented: bool,
    pub displays: Vec<DisplayHdr>,
    pub error: Option<String>,
}

pub use imp::{display_of, displays, probe};

mod imp {
    use super::*;
    use windows::{
        Win32::{
            Foundation::{HMODULE, HWND},
            Graphics::{
                Direct3D::D3D_DRIVER_TYPE_HARDWARE,
                Direct3D11::*,
                Dxgi::{Common::*, *},
            },
        },
        core::Interface,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};

    const PQ: DXGI_COLOR_SPACE_TYPE = DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020;

    /// Every output on every adapter. Query only; never changes display state.
    pub fn displays() -> windows::core::Result<Vec<DisplayHdr>> {
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };
        let mut found = Vec::new();
        let mut a = 0;
        while let Ok(adapter) = unsafe { factory.EnumAdapters1(a) } {
            a += 1;
            let mut o = 0;
            while let Ok(output) = unsafe { adapter.EnumOutputs(o) } {
                o += 1;
                if let Ok(output) = output.cast::<IDXGIOutput6>() {
                    let mut d = DXGI_OUTPUT_DESC1::default();
                    unsafe { output.GetDesc1(&mut d)? };
                    found.push(DisplayHdr {
                        active: d.ColorSpace == PQ,
                        max_nits: d.MaxLuminance,
                        min_nits: d.MinLuminance,
                        max_full_frame_nits: d.MaxFullFrameLuminance,
                    });
                }
            }
        }
        Ok(found)
    }

    /// The monitor that shows `window`. A new factory each time, because an old one keeps
    /// reporting the state from before HDR was switched.
    pub fn display_of(window: usize) -> Option<crate::platform::Display> {
        use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
        let monitor = unsafe { MonitorFromWindow(window as _, MONITOR_DEFAULTTONEAREST) } as isize;
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1().ok()? };
        let mut a = 0;
        while let Ok(adapter) = unsafe { factory.EnumAdapters1(a) } {
            a += 1;
            let mut o = 0;
            while let Ok(output) = unsafe { adapter.EnumOutputs(o) } {
                o += 1;
                let mut d = DXGI_OUTPUT_DESC1::default();
                let Ok(output) = output.cast::<IDXGIOutput6>() else { continue };
                if unsafe { output.GetDesc1(&mut d) }.is_ok() && d.Monitor.0 as isize == monitor {
                    return Some(crate::platform::Display {
                        hdr: d.ColorSpace == PQ,
                        white: sdr_white(&d.DeviceName).unwrap_or(80.0),
                        peak: d.MaxLuminance,
                    });
                }
            }
        }
        None
    }

    /// The "SDR content brightness" the user set for the monitor with this GDI name, in nits.
    fn sdr_white(device: &[u16; 32]) -> Option<f32> {
        use windows_sys::Win32::Devices::Display::*;
        let (mut paths, mut modes) = (0, 0);
        let active = QDC_ONLY_ACTIVE_PATHS;
        if unsafe { GetDisplayConfigBufferSizes(active, &mut paths, &mut modes) } != 0 {
            return None;
        }
        let mut path = vec![DISPLAYCONFIG_PATH_INFO::default(); paths as usize];
        let mut mode = vec![DISPLAYCONFIG_MODE_INFO::default(); modes as usize];
        let status = unsafe {
            QueryDisplayConfig(
                active,
                &mut paths,
                path.as_mut_ptr(),
                &mut modes,
                mode.as_mut_ptr(),
                std::ptr::null_mut(),
            )
        };
        if status != 0 {
            return None;
        }
        path.iter().take(paths as usize).find_map(|p| {
            let mut name = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            name.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            name.header.size = std::mem::size_of_val(&name) as u32;
            name.header.adapterId = p.sourceInfo.adapterId;
            name.header.id = p.sourceInfo.id;
            if unsafe { DisplayConfigGetDeviceInfo(&mut name.header) } != 0
                || name.viewGdiDeviceName != *device
            {
                return None;
            }
            let mut level = DISPLAYCONFIG_SDR_WHITE_LEVEL::default();
            level.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL;
            level.header.size = std::mem::size_of_val(&level) as u32;
            level.header.adapterId = p.targetInfo.adapterId;
            level.header.id = p.targetInfo.id;
            // 1000 stands for the 80 nits of scRGB 1.0.
            (unsafe { DisplayConfigGetDeviceInfo(&mut level.header) } == 0 && level.SDRWhiteLevel > 0)
                .then(|| level.SDRWhiteLevel as f32 * 0.08)
        })
    }

    struct Hidden(isize);
    impl Drop for Hidden {
        fn drop(&mut self) {
            unsafe { DestroyWindow(self.0 as _) };
        }
    }

    pub fn probe() -> ProbeReport {
        let mut report = ProbeReport::default();
        report.displays = displays().unwrap_or_default();
        if let Err(e) = run(&mut report) {
            report.error = Some(e.to_string());
        }
        report
    }

    fn run(r: &mut ProbeReport) -> windows::core::Result<()> {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let raw = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                64,
                64,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        if raw.is_null() {
            return Err(windows::core::Error::from_win32());
        }
        let hidden = Hidden(raw as isize);
        let (mut device, mut context) = (None, None);
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
        }
        let (device, context) = (device.unwrap(), context.unwrap());
        r.device = true;
        let dxgi: IDXGIDevice = device.cast()?;
        let factory: IDXGIFactory2 = unsafe { dxgi.GetAdapter()?.GetParent()? };
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: 64,
            Height: 64,
            Format: DXGI_FORMAT_R10G10B10A2_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            ..Default::default()
        };
        let chain =
            unsafe { factory.CreateSwapChainForHwnd(&device, HWND(hidden.0), &desc, None, None)? };
        r.flip_10bit_swapchain = true;
        let chain3: IDXGISwapChain3 = chain.cast()?;
        let support = unsafe { chain3.CheckColorSpaceSupport(PQ)? };
        r.pq_present_supported =
            support & DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT.0 as u32 != 0;
        if !r.pq_present_supported {
            return Ok(());
        }
        unsafe { chain3.SetColorSpace1(PQ)? };
        r.color_space_set = true;
        let m = Hdr10Metadata::bt2020_default();
        let native = DXGI_HDR_METADATA_HDR10 {
            RedPrimary: m.red,
            GreenPrimary: m.green,
            BluePrimary: m.blue,
            WhitePoint: m.white,
            MaxMasteringLuminance: m.max_mastering,
            MinMasteringLuminance: m.min_mastering,
            MaxContentLightLevel: m.max_content,
            MaxFrameAverageLightLevel: m.max_frame_average,
        };
        let chain4: IDXGISwapChain4 = chain.cast()?;
        unsafe {
            chain4.SetHDRMetaData(
                DXGI_HDR_METADATA_TYPE_HDR10,
                Some(std::slice::from_raw_parts(
                    std::ptr::from_ref(&native).cast::<u8>(),
                    std::mem::size_of::<DXGI_HDR_METADATA_HDR10>(),
                )),
            )?;
        }
        r.metadata_set = true;
        let sample = vec![0u8; 64 * 64 * 3 * 2];
        let packed = crate::hdr::to_r10g10b10a2_pq(&sample, 64, 64, true).ok_or_else(|| {
            windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "pack failed")
        })?;
        let back: ID3D11Texture2D = unsafe { chain.GetBuffer(0)? };
        unsafe {
            context.UpdateSubresource(&back, 0, None, packed.as_ptr().cast(), 64 * 4, 0);
            chain.Present(0, 0).ok()?;
        }
        r.frame_uploaded_and_presented = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hdr_on() -> DisplayHdr {
        DisplayHdr {
            active: true,
            max_nits: 1000.0,
            min_nits: 0.01,
            max_full_frame_nits: 600.0,
        }
    }

    #[test]
    fn plan_requires_every_link_and_otherwise_stays_sdr() {
        let d = hdr_on();
        let sdr = |f| Plan::ToneMapSdr(f);
        assert_eq!(
            plan(false, true, true, Some(&d), None),
            sdr(Fallback::NotRequested)
        );
        assert_eq!(
            plan(true, false, true, Some(&d), None),
            sdr(Fallback::HostSdr)
        );
        assert_eq!(
            plan(true, true, false, Some(&d), None),
            sdr(Fallback::NoPresentSupport)
        );
        assert_eq!(
            plan(true, true, true, None, None),
            sdr(Fallback::DisplayNotHdr)
        );
        let off = DisplayHdr { active: false, ..d };
        assert_eq!(
            plan(true, true, true, Some(&off), None),
            sdr(Fallback::DisplayNotHdr)
        );
        assert_eq!(
            plan(true, true, true, Some(&d), None),
            Plan::Hdr10(Hdr10Metadata::bt2020_default())
        );
    }

    #[test]
    fn host_metadata_maps_to_dxgi_units_with_defaults_for_missing_fields() {
        let m = Metadata {
            primaries: [(34000, 16000), (0, 0), (6000, 2000)],
            white_point: (15635, 16450),
            max_display_luminance: 4000,
            min_display_luminance: 5,
            max_content_light: 1200,
            max_frame_average_light: 300,
            max_full_frame_luminance: 0,
        };
        let h = Hdr10Metadata::from_host(Some(&m));
        assert_eq!((h.red, h.blue), ([34000, 16000], [6000, 2000]));
        assert_eq!(h.green, Hdr10Metadata::bt2020_default().green);
        assert_eq!((h.max_mastering, h.min_mastering), (4000, 5));
        assert_eq!((h.max_content, h.max_frame_average), (1200, 300));
        assert_eq!(
            Hdr10Metadata::from_host(None),
            Hdr10Metadata::bt2020_default()
        );
    }

    #[test]
    fn window_display_agrees_with_the_output_list() {
        let desktop = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetDesktopWindow() };
        // A build machine may have no monitor at all.
        if let Some(d) = display_of(desktop as usize) {
            eprintln!("{d:?}");
            assert!(displays().unwrap().iter().any(|o| o.active == d.hdr && o.max_nits == d.peak));
            assert!((40.0..=1000.0).contains(&d.white));
        }
    }

    #[test]
    fn device_probe_is_ordered_and_never_panics() {
        let r = probe();
        eprintln!("{r:#?}");
        // Each stage implies the previous one.
        assert!(!r.flip_10bit_swapchain || r.device);
        assert!(!r.pq_present_supported || r.flip_10bit_swapchain);
        assert!(!r.color_space_set || r.pq_present_supported);
        assert!(!r.metadata_set || r.color_space_set);
        assert!(!r.frame_uploaded_and_presented || r.metadata_set);
    }
}
