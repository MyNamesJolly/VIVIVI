//! `VIVIVI_SWAPCHAIN_FIT=1` (larpcity 3bde102, as lisan-al-gaib 421150b ports it with a
//! monitor cap): the window's picture is no larger than the monitor.
//!
//! The title's interface plane is 3840x2160 whatever it renders, and the picture takes the
//! largest plane's size: on a 1080p monitor a 1080p scene got a 4K swap chain, every frame
//! copied into it at four times the pixels, shrunk by the system again, with tearing off
//! as for any swap chain larger than the screen. With the switch, the largest plane's size
//! is shrunk to fit the monitor, its shape kept, never below the scene's own size; the
//! planes are drawn into it (`crate::planes`). Off (the default): the largest plane's size,
//! as before.
use std::sync::OnceLock;

type Size = (u32, u32);

/// Whether the switch is on (read once, said once).
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("VIVIVI_SWAPCHAIN_FIT")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"));
        if on {
            tracing::info!("perf: the swap chain is held to the monitor's size (VIVIVI_SWAPCHAIN_FIT)");
        }
        on
    })
}

/// The picture's size for a first plane of size `scene` with the planes `overlays` over
/// it, on a monitor of `monitor` pixels where it is known.
pub(crate) fn resolve(monitor: Option<Size>, scene: Size, overlays: impl Iterator<Item = Size>) -> Size {
    let (w, h) = overlays.fold(scene, |(w, h), (x, y)| (w.max(x), h.max(y)));
    match monitor {
        // A scene larger than the screen is the title's choice, presented as it is.
        Some((mw, mh)) if mw > 0 && mh > 0 && (w > mw || h > mh) && (w, h) != scene => {
            let s = (f64::from(mw) / f64::from(w)).min(f64::from(mh) / f64::from(h));
            let fit = (((f64::from(w) * s).round() as u32).max(1), ((f64::from(h) * s).round() as u32).max(1));
            if fit.0 < scene.0 && fit.1 < scene.1 { scene } else { fit }
        }
        _ => (w, h),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HD: Size = (1920, 1080);
    const UHD: Size = (3840, 2160);

    #[test]
    fn without_a_monitor_the_largest_plane_sizes_the_picture() {
        assert_eq!(resolve(None, (1280, 720), [].into_iter()), (1280, 720));
        assert_eq!(resolve(None, HD, [UHD].into_iter()), UHD);
    }

    #[test]
    fn a_4k_interface_plane_on_a_1080p_monitor_gives_a_1080p_picture() {
        assert_eq!(resolve(Some(HD), HD, [UHD].into_iter()), HD);
        assert_eq!(resolve(Some((2560, 1440)), HD, [UHD].into_iter()), (2560, 1440));
        assert_eq!(resolve(Some(UHD), HD, [UHD].into_iter()), UHD);
        assert_eq!(resolve(Some(HD), (1280, 720), [].into_iter()), (1280, 720));
    }

    #[test]
    fn a_scene_larger_than_the_monitor_is_kept() {
        assert_eq!(resolve(Some(HD), UHD, [].into_iter()), UHD);
        assert_eq!(resolve(Some(HD), (2560, 1440), [UHD].into_iter()), (2560, 1440));
    }
}
