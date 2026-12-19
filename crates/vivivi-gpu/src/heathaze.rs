//! The title's heat haze passes (build 1.0.2.1) and the live `heat_haze`
//! (`F10` / `settings.ini` / `VIVIVI_HEAT_HAZE`) toggle.
//!
//! Identified from `created-shaders.bin` / `created-pipelines.bin` (build 1.0.2.1):
//! - Screen-space heat-haze mask generation (pixel passes writing R8G8B8A8 / B8G8R8A8):
//!   - `0ae87df57872cddb`: `PS_HeatHaze_b2bb4607`
//!   - `a9f81cb27f8acf70`: `PS_HeatHazeDilate_6a754e1f`
//!   - `b2df6d3e752b4000`: `PS_HeatHazeUnderwater_e0d87e5e`
//! - Compute diffusion/in-scattering with binary-compatible non-HeatHaze twins
//!   (identical 8x8 tile dispatch geometry and identical shared descriptor slots
//!   `+288`, `+352`, `+384` UAVs; clean twin omits the 3 HeatHaze SRVs and
//!   HeatHaze velocity UAV `+320`, 203 vs 570 instructions):
//!   - `2c2075d881142585`: `CS_ApplyDiffusionInScattering_HeatHaze_4d282595`
//!     -> clean twin `738d38d6515d3176`: `CS_ApplyDiffusionInScattering_4d282595`
//!   - `731a39171b568298`: `CS_IndirectApplyDiffusionInScattering_HeatHaze_c909c675`
//!     -> clean twin `1a90e86251be0059`: `CS_IndirectApplyDiffusionInScattering_c909c675`
//! - Early-composite HeatHaze pixel passes (tracked for diagnostics; different RTV/slot
//!   layout from `PS_EarlyComposite`, so never swapped directly):
//!   - `82d44f765c54eb89`: `PS_EarlyComposite_HeatHaze_Simple_467d9c8c`
//!   - `1965252b040ab7a1`: `PS_EarlyComposite_HeatHaze_Simple_Downsample_fdfd8d9b`
//!   - `2ec90dde3a54bd61`: `PS_EarlyComposite_HeatHaze_Double_467d9c8c`
//!   - `6866a329e6c04b06`: `PS_EarlyComposite_HeatHaze_Double_Downsample_fdfd8d9b`
//!
//! When `heat_haze = off`:
//! - Mask generation draws (`MaskPass`) are skipped cleanly.
//! - Direct and indirect diffusion/in-scattering HeatHaze compute pipelines
//!   (`DiffusionDirect` / `DiffusionIndirect`) transparently resolve to the
//!   title's own non-HeatHaze compute twins (`CleanDiffusionDirect` /
//!   `CleanDiffusionIndirect`) inside `pipeline::host_pipeline`.
//! - No shader edits are required (`Cache: NONE`) and toggling takes effect live.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use crate::pipeline::Pending;

pub const PS_HEAT_HAZE_HASH: &str = "0ae87df57872cddb";
pub const PS_HEAT_HAZE_DILATE_HASH: &str = "a9f81cb27f8acf70";
pub const PS_HEAT_HAZE_UNDERWATER_HASH: &str = "b2df6d3e752b4000";

pub const CS_DIFFUSION_HH_HASH: &str = "2c2075d881142585";
pub const CS_DIFFUSION_CLEAN_HASH: &str = "738d38d6515d3176";
pub const CS_INDIRECT_DIFFUSION_HH_HASH: &str = "731a39171b568298";
pub const CS_INDIRECT_DIFFUSION_CLEAN_HASH: &str = "1a90e86251be0059";

pub const PS_EARLY_COMPOSITE_HH_SIMPLE_HASH: &str = "82d44f765c54eb89";
pub const PS_EARLY_COMPOSITE_HH_SIMPLE_DOWNSAMPLE_HASH: &str = "1965252b040ab7a1";
pub const PS_EARLY_COMPOSITE_HH_DOUBLE_HASH: &str = "2ec90dde3a54bd61";
pub const PS_EARLY_COMPOSITE_HH_DOUBLE_DOWNSAMPLE_HASH: &str = "6866a329e6c04b06";

/// Classification of a pipeline with respect to the title's heat haze effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    None,
    /// `PS_HeatHaze`, `PS_HeatHazeDilate`, `PS_HeatHazeUnderwater` — skipped when off.
    MaskPass,
    /// `CS_ApplyDiffusionInScattering_HeatHaze` — swapped to `CleanDiffusionDirect` when off.
    DiffusionDirect,
    /// `CS_IndirectApplyDiffusionInScattering_HeatHaze` — swapped to `CleanDiffusionIndirect` when off.
    DiffusionIndirect,
    /// `CS_ApplyDiffusionInScattering` — clean twin registered at creation.
    CleanDiffusionDirect,
    /// `CS_IndirectApplyDiffusionInScattering` — clean twin registered at creation.
    CleanDiffusionIndirect,
    /// `PS_EarlyComposite_HeatHaze_*` — logged once if drawn.
    EarlyComposite,
}

impl Kind {
    #[inline]
    pub(crate) const fn is_compute_swap(self) -> bool {
        matches!(self, Self::DiffusionDirect | Self::DiffusionIndirect)
    }
}

static OFF: AtomicBool = AtomicBool::new(false);
static CLEAN_DIRECT: OnceLock<Arc<Pending>> = OnceLock::new();
static CLEAN_INDIRECT: OnceLock<Arc<Pending>> = OnceLock::new();

/// Turns heat haze off (`true`) or back to the title's default (`false`).
pub fn set_off(off: bool) {
    OFF.store(off, Ordering::Relaxed);
}

/// Whether heat haze is currently turned off.
#[inline]
pub fn is_off() -> bool {
    OFF.load(Ordering::Relaxed)
}

/// Classifies a single shader container hash (16 lower-case hex digits).
#[inline]
pub(crate) fn classify_hash(hash: &str) -> Kind {
    match hash {
        PS_HEAT_HAZE_HASH | PS_HEAT_HAZE_DILATE_HASH | PS_HEAT_HAZE_UNDERWATER_HASH => {
            Kind::MaskPass
        }
        CS_DIFFUSION_HH_HASH => Kind::DiffusionDirect,
        CS_INDIRECT_DIFFUSION_HH_HASH => Kind::DiffusionIndirect,
        CS_DIFFUSION_CLEAN_HASH => Kind::CleanDiffusionDirect,
        CS_INDIRECT_DIFFUSION_CLEAN_HASH => Kind::CleanDiffusionIndirect,
        PS_EARLY_COMPOSITE_HH_SIMPLE_HASH
        | PS_EARLY_COMPOSITE_HH_SIMPLE_DOWNSAMPLE_HASH
        | PS_EARLY_COMPOSITE_HH_DOUBLE_HASH
        | PS_EARLY_COMPOSITE_HH_DOUBLE_DOWNSAMPLE_HASH => Kind::EarlyComposite,
        _ => Kind::None,
    }
}

/// Registers a clean non-HeatHaze compute twin when the title creates it.
pub(crate) fn register_clean(kind: Kind, host: &Arc<Pending>) {
    match kind {
        Kind::CleanDiffusionDirect => {
            if CLEAN_DIRECT.set(Arc::clone(host)).is_ok() {
                tracing::info!(
                    hash = CS_DIFFUSION_CLEAN_HASH,
                    "heat haze: registered clean twin CS_ApplyDiffusionInScattering (heat_haze off swaps to it)"
                );
            }
        }
        Kind::CleanDiffusionIndirect => {
            if CLEAN_INDIRECT.set(Arc::clone(host)).is_ok() {
                tracing::info!(
                    hash = CS_INDIRECT_DIFFUSION_CLEAN_HASH,
                    "heat haze: registered clean twin CS_IndirectApplyDiffusionInScattering (heat_haze off swaps to it)"
                );
            }
        }
        _ => {}
    }
}

/// Returns the clean non-HeatHaze compute twin for a HeatHaze compute pipeline.
#[inline]
pub(crate) fn clean_host(kind: Kind) -> Option<&'static Arc<Pending>> {
    match kind {
        Kind::DiffusionDirect => CLEAN_DIRECT.get(),
        Kind::DiffusionIndirect => CLEAN_INDIRECT.get(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_known_heat_haze_hashes() {
        assert_eq!(classify_hash(PS_HEAT_HAZE_HASH), Kind::MaskPass);
        assert_eq!(classify_hash(PS_HEAT_HAZE_DILATE_HASH), Kind::MaskPass);
        assert_eq!(classify_hash(PS_HEAT_HAZE_UNDERWATER_HASH), Kind::MaskPass);
        assert_eq!(classify_hash(CS_DIFFUSION_HH_HASH), Kind::DiffusionDirect);
        assert_eq!(classify_hash(CS_INDIRECT_DIFFUSION_HH_HASH), Kind::DiffusionIndirect);
        assert_eq!(classify_hash(CS_DIFFUSION_CLEAN_HASH), Kind::CleanDiffusionDirect);
        assert_eq!(classify_hash(CS_INDIRECT_DIFFUSION_CLEAN_HASH), Kind::CleanDiffusionIndirect);
        assert_eq!(classify_hash(PS_EARLY_COMPOSITE_HH_SIMPLE_DOWNSAMPLE_HASH), Kind::EarlyComposite);
        assert_eq!(classify_hash("0000000000000000"), Kind::None);
        assert!(Kind::DiffusionDirect.is_compute_swap());
        assert!(Kind::DiffusionIndirect.is_compute_swap());
        assert!(!Kind::MaskPass.is_compute_swap());
        assert!(!Kind::None.is_compute_swap());
    }

    #[test]
    fn heat_haze_switch_defaults_on_and_toggles_cleanly() {
        let prev = is_off();
        set_off(false);
        assert!(!is_off());
        set_off(true);
        assert!(is_off());
        set_off(prev);
    }
}
