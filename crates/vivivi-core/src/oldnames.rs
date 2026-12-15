//! The project's old name, larp (renamed VIVIVI on 7 Dec 2026): its switches
//! and folders are still taken.
//!
//! - Every `LARP_X` set while `VIVIVI_X` is not is copied to `VIVIVI_X`
//!   ([`adopt_old_switches`]), so old scripts and shortcuts keep working; an
//!   old `LARP_LOG` filter's crate targets (`larp_gpu::host`, `larp=debug`)
//!   are renamed with it.
//! - The source tree's old marker `.larp-root` counts as the marker
//!   ([`crate::policy`]), and `%LOCALAPPDATA%\larp` is used where it exists
//!   and `%LOCALAPPDATA%\vivivi` does not ([`crate::config`]).

/// Copies every `LARP_X` that is set to `VIVIVI_X` where that is not set.
/// Call first in `main`, before any thread starts (it sets the process's
/// environment).
pub fn adopt_old_switches() {
    let old: Vec<(String, std::ffi::OsString)> = std::env::vars_os()
        .filter_map(|(name, value)| {
            let rest = name.to_str()?.strip_prefix("LARP_")?.to_owned();
            Some((rest, value))
        })
        .collect();
    for (rest, value) in old {
        let new = format!("VIVIVI_{rest}");
        if std::env::var_os(&new).is_some() {
            continue;
        }
        let value = match value.to_str() {
            Some(text) if rest == "LOG" => rename_log_targets(text).into(),
            _ => value,
        };
        // SAFETY: called first in `main`, before any thread of this process
        // starts, so nothing reads the environment meanwhile.
        unsafe { std::env::set_var(&new, value) };
    }
}

/// A log filter's directives with the old crate targets renamed: `larp`,
/// `larp_<crate>` and `larp::…` at a directive's start become `vivivi…`.
pub fn rename_log_targets(filter: &str) -> String {
    filter
        .split(',')
        .map(|directive| {
            let lead = directive.len() - directive.trim_start().len();
            let (space, d) = directive.split_at(lead);
            let renamed = match d.strip_prefix("larp") {
                Some(rest) if rest.is_empty() || rest.starts_with(['_', '=', ':', '[']) => format!("vivivi{rest}"),
                _ => d.to_owned(),
            };
            format!("{space}{renamed}")
        })
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::rename_log_targets;

    #[test]
    fn old_log_targets_take_the_new_name() {
        assert_eq!(rename_log_targets("info"), "info");
        assert_eq!(rename_log_targets("info,larp=debug"), "info,vivivi=debug");
        assert_eq!(rename_log_targets("info, larp_gpu::tablefill=debug"), "info, vivivi_gpu::tablefill=debug");
        assert_eq!(rename_log_targets("larp_shader=trace,warn"), "vivivi_shader=trace,warn");
        assert_eq!(rename_log_targets("larp"), "vivivi");
        // Only a crate target at a directive's start: another word stays.
        assert_eq!(rename_log_targets("larpish=debug,wgpu=warn"), "larpish=debug,wgpu=warn");
    }
}
