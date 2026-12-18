//! Translations first, the longest first: at the start the workers translate
//! the listed pipelines' programs before they make pipelines
//! (`make::Queue`'s translation lane), ordered by what each took the last
//! time it was translated ([`FILE`]), else by its container's size.
//!
//! Made with its pipelines, a program's translation was made by the first
//! worker whose pipeline needed it, in the order the pipelines are listed:
//! the longest (tens of seconds) came when they came, some near the end, and
//! the hold ended with one or two workers still at them, the others idle and
//! the pipelines that needed them waiting. Longest first, the last
//! translations to end are short ones, and the pipelines after them find
//! theirs made.
//!
//! `VIVIVI_TRANSLATE_FIRST=0` (or `off`): no translation lane, no file;
//! each translation is made by the first pipeline that needs it, as before.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use super::Shader;

/// Beside the lists of the title's creations: `<hash> <t|q> <ms>` a line,
/// a program's translation (`t`) or its quad mask variant's (`q`) and the
/// most it took when made here (over [`NOTED_FROM`]).
const FILE: &str = "translation-ms.txt";

/// Shorter translations are not noted: their order matters little.
const NOTED_FROM: Duration = Duration::from_millis(20);

/// `VIVIVI_TRANSLATE_FIRST` (default on; `0` or `off`).
pub(crate) fn first_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("VIVIVI_TRANSLATE_FIRST")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"));
        tracing::info!(
            on,
            "pipelines: the listed pipelines' programs are translated first, the longest first (VIVIVI_TRANSLATE_FIRST)"
        );
        on
    })
}

type Times = HashMap<(String, bool), u32>;

fn parse(text: &str) -> Times {
    let mut times = Times::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(hash), Some(kind), Some(ms)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let Ok(ms) = ms.parse::<u32>() else { continue };
        let quad = match kind {
            "t" => false,
            "q" => true,
            _ => continue,
        };
        let at = times.entry((hash.to_owned(), quad)).or_insert(0);
        *at = (*at).max(ms);
    }
    times
}

fn text(times: &Times) -> String {
    let mut lines: Vec<String> =
        times.iter().map(|((hash, quad), ms)| format!("{hash} {} {ms}", if *quad { 'q' } else { 't' })).collect();
    lines.sort();
    lines.iter().map(|l| format!("{l}\n")).collect()
}

/// The times on disk, read once.
fn known() -> &'static Times {
    static KNOWN: OnceLock<Times> = OnceLock::new();
    KNOWN.get_or_init(|| {
        super::blobs::dir()
            .and_then(|dir| std::fs::read_to_string(dir.join(FILE)).ok())
            .map(|t| parse(&t))
            .unwrap_or_default()
    })
}

/// Times noted this run, not on disk yet.
static NEW: Mutex<Option<Times>> = Mutex::new(None);

/// The translation of `hash` (its quad mask variant's with `quad`) was made
/// here in `took` (`super::timed`).
pub(crate) fn note(hash: &str, quad: bool, took: Duration) {
    if took < NOTED_FROM || !first_on() {
        return;
    }
    let ms = took.as_millis().min(u128::from(u32::MAX)) as u32;
    let mut new = NEW.lock().unwrap_or_else(|e| e.into_inner());
    let at = new.get_or_insert_with(Times::new).entry((hash.to_owned(), quad)).or_insert(0);
    *at = (*at).max(ms);
}

/// Whether times noted this run wait to be written ([`flush`]).
pub(crate) fn waiting() -> bool {
    NEW.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|n| !n.is_empty())
}

/// Writes the times noted this run with those on disk (the blobs' writer,
/// at a save of the lists and at the end).
pub(crate) fn flush() {
    let Some(new) = NEW.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let Some(dir) = super::blobs::dir() else { return };
    let path = dir.join(FILE);
    // What is on disk now (an earlier flush of this run included).
    let mut times = std::fs::read_to_string(&path).map(|t| parse(&t)).unwrap_or_default();
    for (key, ms) in new {
        let at = times.entry(key).or_insert(0);
        *at = (*at).max(ms);
    }
    let tmp = path.with_extension("tmp");
    let written = std::fs::write(&tmp, text(&times)).and_then(|()| std::fs::rename(&tmp, &path));
    if let Err(e) = written {
        tracing::debug!(error = %e, "pipelines: the translations' times are not written");
    }
}

/// Orders `jobs` (a program, and whether its quad mask variant's) longest
/// first: those with a time on disk by it, then the others by their
/// container's size.
pub(crate) fn order(jobs: &mut [(Arc<Shader>, bool)]) {
    order_by(jobs, known(), |s| (s.hash.as_str(), s.container.len()));
}

fn order_by<T>(jobs: &mut [(T, bool)], times: &Times, of: impl Fn(&T) -> (&str, usize)) {
    jobs.sort_by_cached_key(|(s, quad)| {
        let (hash, size) = of(s);
        let ms = times.get(&(hash.to_owned(), *quad)).copied();
        // Known first, longest first; then the largest.
        (ms.is_none(), std::cmp::Reverse(ms.unwrap_or(0)), std::cmp::Reverse(size))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_back_the_most_each_took() {
        let times = parse("aa t 30\naa t 50\naa q 70\nbb t x\nbad\ncc z 9\n");
        assert_eq!(times.get(&("aa".to_owned(), false)), Some(&50));
        assert_eq!(times.get(&("aa".to_owned(), true)), Some(&70));
        assert_eq!(times.len(), 2);
        assert_eq!(parse(&text(&times)), times);
    }

    #[test]
    fn known_longest_first_then_the_largest() {
        let times = parse("slow t 9000\nmid t 300\nmid q 5000\n");
        let mut jobs = vec![
            (("small", 10), false),
            (("mid", 99), false),
            (("big", 500), false),
            (("slow", 1), false),
            (("mid", 99), true),
        ];
        order_by(&mut jobs, &times, |s| (s.0, s.1));
        let order: Vec<(&str, bool)> = jobs.iter().map(|((h, _), q)| (*h, *q)).collect();
        assert_eq!(order, vec![("slow", false), ("mid", true), ("mid", false), ("big", false), ("small", false)]);
    }
}
