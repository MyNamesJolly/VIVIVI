//! Windows DisplayConfig HDR auto-toggle (`VIVIVI_HDR_AUTO`, default ON when `VIVIVI_HDR=1`,
//! `0`/`off`/`false`/`no` disables).
//!
//! Enables Windows HDR on the display the game presents on (the game window's monitor, else the
//! primary monitor) when `VIVIVI_HDR=1`, the monitor supports HDR, and Windows currently has HDR
//! switched off. Restores HDR back off when the process exits ([`restore`], also registered via
//! `atexit`), only if this run turned it on.
//!
//! After RHI's HDR Auto-Toggle (RankFTW/RHI, GPL-3.0; its `HdrAutoToggle`); written here against
//! Windows' DisplayConfig calls.

use std::sync::{Mutex, Once};

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFOEXW,
    MonitorFromPoint, MonitorFromWindow,
};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Luid {
    low: u32,
    high: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Header {
    kind: u32,
    size: u32,
    adapter: Luid,
    id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PathInfo {
    source_adapter: Luid,
    source_id: u32,
    source_mode: u32,
    source_flags: u32,
    target_adapter: Luid,
    target_id: u32,
    target_rest: [u32; 9],
    flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ModeInfo {
    bytes: [u32; 16],
}

#[repr(C)]
struct ColorInfo {
    header: Header,
    value: u32,
    encoding: u32,
    bits: u32,
}

#[repr(C)]
struct ColorState {
    header: Header,
    value: u32,
}

#[repr(C)]
struct SourceName {
    header: Header,
    name: [u16; 32],
}

const QDC_ONLY_ACTIVE_PATHS: u32 = 2;
const GET_SOURCE_NAME: u32 = 1;
const GET_ADVANCED_COLOR_INFO: u32 = 9;
const SET_ADVANCED_COLOR_STATE: u32 = 10;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetDisplayConfigBufferSizes(flags: u32, paths: *mut u32, modes: *mut u32) -> i32;
    fn QueryDisplayConfig(
        flags: u32,
        paths: *mut u32,
        path: *mut PathInfo,
        modes: *mut u32,
        mode: *mut ModeInfo,
        topology: *mut u32,
    ) -> i32;
    fn DisplayConfigGetDeviceInfo(packet: *mut Header) -> i32;
    fn DisplayConfigSetDeviceInfo(packet: *const Header) -> i32;
}

unsafe extern "C" {
    fn atexit(cb: extern "C" fn()) -> i32;
}

extern "C" fn atexit_restore() {
    restore();
}

/// The target this run switched HDR on for (to switch it off at the end).
static TURNED_ON: Mutex<Option<(Luid, u32)>> = Mutex::new(None);

/// Parses `VIVIVI_HDR` + `VIVIVI_HDR_AUTO`: returns true when HDR is requested and auto-toggle
/// is not explicitly disabled (`0`/`off`/`false`/`no`).
pub fn parse_auto_enabled(hdr: Option<&str>, auto: Option<&str>) -> bool {
    let hdr_on = hdr.is_some_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "on" | "true" | "yes"
        )
    });
    if !hdr_on {
        return false;
    }
    let auto_off = auto.is_some_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "0" | "off" | "false" | "no"
        )
    });
    !auto_off
}

/// Resolves the GDI monitor device name (`\\.\DISPLAY1`, etc.) for the title window if visible,
/// else the primary monitor.
fn device_for_hdr() -> Option<String> {
    // SAFETY: plain GDI monitor queries with properly sized `MONITORINFOEXW`.
    unsafe {
        let monitor = crate::host::title_window_hwnd()
            .map(|hwnd| MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST))
            .filter(|m| !m.is_invalid())
            .unwrap_or_else(|| {
                MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
            });
        if monitor.is_invalid() {
            return None;
        }
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(monitor, (&raw mut info.monitorInfo)).as_bool() {
            return None;
        }
        let end = info
            .szDevice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(info.szDevice.len());
        Some(String::from_utf16_lossy(&info.szDevice[..end]))
    }
}

/// The active display path whose source is the GDI device `device` (`\\.\DISPLAY1`): its target.
fn target_of(device: &str) -> Option<(Luid, u32)> {
    let (mut np, mut nm) = (0u32, 0u32);
    // SAFETY: Windows' own calls with buffers of the sizes it gives.
    unsafe {
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm) != 0 {
            return None;
        }
        let mut paths = vec![
            PathInfo {
                source_adapter: Luid::default(),
                source_id: 0,
                source_mode: 0,
                source_flags: 0,
                target_adapter: Luid::default(),
                target_id: 0,
                target_rest: [0; 9],
                flags: 0,
            };
            np as usize
        ];
        let mut modes = vec![ModeInfo { bytes: [0; 16] }; nm as usize];
        if QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut np,
            paths.as_mut_ptr(),
            &mut nm,
            modes.as_mut_ptr(),
            std::ptr::null_mut(),
        ) != 0
        {
            return None;
        }
        for p in &paths[..np as usize] {
            let mut n = SourceName {
                header: Header {
                    kind: GET_SOURCE_NAME,
                    size: size_of::<SourceName>() as u32,
                    adapter: p.source_adapter,
                    id: p.source_id,
                },
                name: [0; 32],
            };
            if DisplayConfigGetDeviceInfo(&mut n.header) != 0 {
                continue;
            }
            let end = n.name.iter().position(|&c| c == 0).unwrap_or(32);
            if String::from_utf16_lossy(&n.name[..end]).eq_ignore_ascii_case(device) {
                return Some((p.target_adapter, p.target_id));
            }
        }
    }
    None
}

/// `(supported, on)` of HDR on a target.
fn state(t: (Luid, u32)) -> Option<(bool, bool)> {
    let mut c = ColorInfo {
        header: Header {
            kind: GET_ADVANCED_COLOR_INFO,
            size: size_of::<ColorInfo>() as u32,
            adapter: t.0,
            id: t.1,
        },
        value: 0,
        encoding: 0,
        bits: 0,
    };
    // SAFETY: a packet of the size it says.
    (unsafe { DisplayConfigGetDeviceInfo(&mut c.header) } == 0)
        .then_some((c.value & 1 != 0, c.value & 2 != 0))
}

fn set(t: (Luid, u32), on: bool) -> bool {
    let s = ColorState {
        header: Header {
            kind: SET_ADVANCED_COLOR_STATE,
            size: size_of::<ColorState>() as u32,
            adapter: t.0,
            id: t.1,
        },
        value: u32::from(on),
    };
    // SAFETY: a packet of the size it says.
    unsafe { DisplayConfigSetDeviceInfo(&s.header) == 0 }
}

/// Before HDR display queries / swap chain creation: switches Windows HDR on for the game's
/// monitor if `VIVIVI_HDR=1`, `VIVIVI_HDR_AUTO` is not disabled, the monitor can show HDR, and
/// Windows currently has HDR off. Idempotent (runs at most once per process).
pub fn start() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let hdr = std::env::var("VIVIVI_HDR")
            .or_else(|_| std::env::var("DARNER_HDR"))
            .ok();
        let auto = std::env::var("VIVIVI_HDR_AUTO").ok();
        if !parse_auto_enabled(hdr.as_deref(), auto.as_deref()) {
            return;
        }
        let Some(device) = device_for_hdr() else {
            tracing::info!("HDR auto-toggle: could not resolve target monitor device; Windows HDR left as it is");
            return;
        };
        let Some(t) = target_of(&device) else {
            tracing::info!(
                device,
                "HDR auto-toggle: the monitor's display path not found; Windows HDR left as it is"
            );
            return;
        };
        match state(t) {
            Some((true, false)) => {
                if set(t, true) {
                    *TURNED_ON.lock().unwrap_or_else(|e| e.into_inner()) = Some(t);
                    // SAFETY: `atexit_restore` is a plain `extern "C"` callback.
                    unsafe {
                        let _ = atexit(atexit_restore);
                    }
                    tracing::info!(
                        device,
                        "HDR auto-toggle: Windows HDR switched on for the game (off again when it ends; VIVIVI_HDR_AUTO=0 leaves it)"
                    );
                    // The display takes a moment to change mode before DXGI reports PQ.
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                } else {
                    tracing::warn!(device, "HDR auto-toggle: Windows refused to switch HDR on");
                }
            }
            Some((false, _)) => tracing::info!(
                device,
                "HDR auto-toggle: this monitor cannot show HDR; the game runs in SDR"
            ),
            Some((true, true)) => {
                tracing::info!(device, "HDR auto-toggle: Windows HDR already on")
            }
            None => tracing::info!(device, "HDR auto-toggle: the monitor's HDR state not read"),
        }
    });
}

/// At exit / failure: switches Windows HDR off again if [`start`] switched it on.
pub fn restore() {
    if let Some(t) = TURNED_ON.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = set(t, false);
    }
}

#[cfg(test)]
mod tests {
    use super::parse_auto_enabled;

    #[test]
    fn layouts() {
        assert_eq!(size_of::<super::Header>(), 20);
        assert_eq!(size_of::<super::PathInfo>(), 72);
        assert_eq!(size_of::<super::ModeInfo>(), 64);
        assert_eq!(size_of::<super::ColorInfo>(), 32);
        assert_eq!(size_of::<super::ColorState>(), 24);
        assert_eq!(size_of::<super::SourceName>(), 84);
    }

    #[test]
    fn auto_env_defaults_on_when_hdr_enabled_and_disables_explicitly() {
        // Off whenever VIVIVI_HDR is unset or off.
        assert!(!parse_auto_enabled(None, None));
        assert!(!parse_auto_enabled(Some("0"), None));
        assert!(!parse_auto_enabled(Some("off"), Some("1")));

        // Default ON when VIVIVI_HDR=1 and VIVIVI_HDR_AUTO is unset or truthy.
        assert!(parse_auto_enabled(Some("1"), None));
        assert!(parse_auto_enabled(Some("on"), None));
        assert!(parse_auto_enabled(Some("true"), Some("1")));
        assert!(parse_auto_enabled(Some("1"), Some("on")));

        // Disabled by VIVIVI_HDR_AUTO=0 / off / false / no.
        assert!(!parse_auto_enabled(Some("1"), Some("0")));
        assert!(!parse_auto_enabled(Some("1"), Some(" off ")));
        assert!(!parse_auto_enabled(Some("1"), Some("FALSE")));
        assert!(!parse_auto_enabled(Some("1"), Some("no")));
    }
}
