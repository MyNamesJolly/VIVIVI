//! Environment-variable feature flags for GPU CPU-overhead optimizations.
//! Every optimization defaults to ON; set `<FLAG>=0` or `<FLAG>=off` to
//! disable it for A/B testing without rebuilding.

use std::sync::OnceLock;

#[inline]
pub(crate) fn env_bool(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = std::env::var_os(var)
            .is_none_or(|v| v != "0" && !v.eq_ignore_ascii_case("off"));
        tracing::info!(on, "perf: {label} ({var})");
        on
    })
}

/// An opt-in switch: on only for `1`, `on` or `true`; read once and said.
#[inline]
pub(crate) fn env_opt_in(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = std::env::var(var).is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"));
        if on {
            tracing::info!(on, "perf: {label} ({var})");
        }
        on
    })
}

/// `VIVIVI_COPY_SIGNAL_EARLY=0` (larp-amd #832, 8ae9593): the copy queue's fence is
/// signalled right behind a submission's uploads, not first where a queue goes behind
/// them, so the copy queue runs them while the submission is still prepared. Default on.
#[inline]
pub(crate) fn copy_signal_early() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "VIVIVI_COPY_SIGNAL_EARLY", "copy fence signalled right behind a submission's uploads")
}

/// `VIVIVI_COPIES_FIRST=0` (stream-study.md F, 11 Dec): a submission's copy-queue sends and
/// the copy fence's signal go ahead of its preparation and texture sends. Default on.
#[inline]
pub(crate) fn copies_first() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "VIVIVI_COPIES_FIRST", "copy-queue sends ahead of a submission's texture sends")
}

/// `VIVIVI_FED_GPU_UPLOAD=1` (larp-amd #832, 559892e): the fed graphics heap
/// (`crate::heapfeed`) is a buffer in a `D3D12_HEAP_TYPE_GPU_UPLOAD` heap the CPU maps, and
/// an announcement writes the title's bytes there, where the shaders read them: no staging
/// arenas, no copies on the copy queue, no copy-fence wait for the graphics queue. Needs
/// GPU upload heaps (resizable BAR); without them the feed stages and copies as before.
/// Off by default.
#[inline]
pub(crate) fn fed_gpu_upload() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_opt_in(&ON, "VIVIVI_FED_GPU_UPLOAD", "the fed graphics heap written by the CPU in the card's memory")
}

#[inline]
pub(crate) fn fast_heap_tables() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "VIVIVI_FAST_HEAP_TABLES", "fast heap table cache")
}

#[inline]
pub(crate) fn opt_copy_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "VIVIVI_OPT_COPY_BATCH", "copy-upload batching & coalescing")
}

#[inline]
pub(crate) fn opt_view_mirror() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "VIVIVI_OPT_VIEW_MIRROR", "descriptor view mirror fast path")
}

#[inline]
pub(crate) fn opt_list_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "VIVIVI_OPT_LIST_REUSE", "command-list reset/recycle fast path")
}

#[inline]
pub(crate) fn opt_release_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "VIVIVI_OPT_RELEASE_HELD",
        "non-blocking release_held + bounded COM reaper",
    )
}

/// `VIVIVI_OPT_SKIP_UNTOUCHED_LISTS=0` (larpcity/larp #1230; default on): a
/// title list that holds no work is not sent to the queue.
#[inline]
pub(crate) fn opt_skip_untouched_lists() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "VIVIVI_OPT_SKIP_UNTOUCHED_LISTS",
        "skip submitting untouched title command lists",
    )
}

/// `VIVIVI_PERF_WATCH_INDEX=0`: the heap buffer views pass finds the slots a change of host copies names by a
/// walk over every watched range, as before 7 Dec (default: through the index of watched ranges by start).
#[inline]
pub(crate) fn watch_index() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "VIVIVI_PERF_WATCH_INDEX", "heap pass: watched ranges found through their index")
}

/// `VIVIVI_INLINE_SMALL_COPIES=0`: route all non-readback buffer uploads through the copy queue
/// even when small (default ON: inline <=4 MiB `pieces` + `owned_sends` batches onto GRAPHICS
/// to avoid WDDM2 cross-queue fence-wait bubbles).
#[inline]
pub(crate) fn inline_small_copies() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "VIVIVI_INLINE_SMALL_COPIES",
        "inline small copy-queue batches onto the graphics queue",
    )
}

/// `VIVIVI_MERGE_PRE_LISTS=0`: execute each pre-submission upload list (`object_send`,
/// `small_and_heap_send`, `mips_send`, `texture_drain`) in its own `ExecuteCommandLists`
/// call instead of coalescing them with the submission's `send_groups` call.
#[inline]
pub(crate) fn merge_pre_lists() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "VIVIVI_MERGE_PRE_LISTS",
        "coalesce pre-submission upload lists into submission ExecuteCommandLists",
    )
}

/// `VIVIVI_OPT_OWNED_DIFF=0`: always re-upload entire CPU-written buffer objects
/// (`bufobj`) on every write-lock close and open-lock submission (default ON:
/// AVX2 dirty-span diff against a per-object CPU mirror uploads only modified
/// 64 B-aligned spans via `CopyBufferRegion` and skips unchanged submissions).
#[inline]
pub(crate) fn opt_owned_diff() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "VIVIVI_OPT_OWNED_DIFF",
        "dirty-span AVX2 diff for CPU-written buffer object uploads",
    )
}

/// `VIVIVI_OPT_REUSE_FAST=0`: always call `clear()` on reused maps/sets even
/// when already empty (default ON: skip empty-table `clear()` memsets during
/// `list::recycle_all` / `State::clear_batched`).
#[inline]
pub(crate) fn opt_reuse_fast() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "VIVIVI_OPT_REUSE_FAST",
        "skip empty HashMap/HashSet clears in list recycling",
    )
}

/// `VIVIVI_OPT_BARRIER_STACK=0`: allocate heap `Vec`s per `barrier_groups`
/// record/replay call in `list::thin` (default ON: use stack arrays for `<= 8`
/// barrier groups to eliminate 5 heap allocs/frees per `Barrier` call).
#[inline]
pub(crate) fn opt_barrier_stack() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "VIVIVI_OPT_BARRIER_STACK",
        "stack-backed zero-alloc barrier_groups record and replay",
    )
}
