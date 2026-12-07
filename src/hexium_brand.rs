//! Hexium: every translated UI string (tray tooltip and menu, sidebar,
//! settings, notices) names the app "Hexium" instead of "Hex". Applied once in
//! `desktop::i18n::tr`, so upstream's strings and translation tables stay
//! untouched. "Hex Microphone" keeps its name: it is the macOS audio driver's
//! device name.
//!
//! Linux names the app outside `tr` too: the desktop entries Hex writes and
//! rewrites (launcher, Launch at login) and the tray item's title go through
//! [`shown`] and [`entry_names`].

use std::collections::HashMap;
use std::sync::Mutex;

const KEEP: &[&str] = &["Hex Microphone"];
/// Distinct branded strings kept; past this, text is returned as it came.
const MAX_CACHED: usize = 4096;

/// `text` with the app's name as Hexium.
pub(crate) fn brand(text: &str) -> &str {
    if !crate::app_paths::HEXIUM || !names_hex(text) {
        return text;
    }
    static CACHE: Mutex<Option<HashMap<String, &'static str>>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let cache = cache.get_or_insert_with(HashMap::new);
    if let Some(branded) = cache.get(text) {
        return branded;
    }
    if cache.len() >= MAX_CACHED {
        return text;
    }
    let branded: &'static str = Box::leak(rename(text).into_boxed_str());
    cache.insert(text.to_owned(), branded);
    branded
}

/// [`brand`] outside tests, like `desktop::i18n::tr`: upstream's tests keep
/// checking Hex's own text.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn shown(text: &str) -> &str {
    #[cfg(not(test))]
    return brand(text);
    #[cfg(test)]
    text
}

/// A desktop entry with each `Name=` (the app's and its actions') branded.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn entry_names(entry: &str) -> String {
    let mut out = String::with_capacity(entry.len() + 16);
    for line in entry.lines() {
        match line.strip_prefix("Name=") {
            Some(name) => {
                out.push_str("Name=");
                out.push_str(brand(name));
            }
            None => out.push_str(line),
        }
        out.push('\n');
    }
    out
}

fn names_hex(text: &str) -> bool {
    hex_words(text).next().is_some()
}

/// Byte offsets of each standalone "Hex" that is not part of a kept name.
fn hex_words(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.match_indices("Hex")
        .map(|(at, _)| at)
        .filter(move |&at| {
            let before = text[..at].chars().next_back();
            let after = text[at + 3..].chars().next();
            !before.is_some_and(char::is_alphanumeric)
                && !after.is_some_and(char::is_alphanumeric)
                && !KEEP.iter().any(|keep| text[at..].starts_with(keep))
        })
}

fn rename(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut last = 0;
    for at in hex_words(text) {
        out.push_str(&text[last..at]);
        out.push_str("Hexium");
        last = at + 3;
    }
    out.push_str(&text[last..]);
    out
}

/// The Modes editor's correction placeholders, translated. Without OpenCode
/// their example words are Hex's; every language keeps the example word as
/// written, so the translations stay as they are.
fn example(translated: &str, upstream: &str, ours: &str) -> String {
    if crate::app_paths::OPENCODE {
        translated.to_owned()
    } else {
        translated.replace(upstream, ours)
    }
}

pub(crate) fn phrase_hint() -> String {
    example(
        crate::desktop::i18n::tr("Spoken phrase (e.g. open code)"),
        "open code",
        "hex app",
    )
}

pub(crate) fn output_hint() -> String {
    example(
        crate::desktop::i18n::tr("Replacement (e.g. OpenCode)"),
        "OpenCode",
        "Hex",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_is_called_hexium() {
        assert_eq!(brand("Quit Hex"), "Quit Hexium");
        assert_eq!(
            brand("Hex Dictation: recording"),
            "Hexium Dictation: recording"
        );
        assert_eq!(brand("Hex's settings.json"), "Hexium's settings.json");
        assert_eq!(brand("Quitter Hex"), "Quitter Hexium");
    }

    #[test]
    fn other_words_and_device_names_are_left_alone() {
        assert_eq!(brand("Download Hexium update"), "Download Hexium update");
        assert_eq!(brand("hex app"), "hex app");
        assert_eq!(brand("Hexagon"), "Hexagon");
        assert_eq!(
            brand("Hex Microphone is the system default, so Hex listens to {}"),
            "Hex Microphone is the system default, so Hexium listens to {}"
        );
    }

    #[test]
    fn linux_desktop_entries_name_hexium() {
        let entry = "[Desktop Entry]\nName=Hex\nIcon=anomaly.hex\nExec=\"/opt/hex\"\n\n[Desktop Action quit]\nName=Quit Hex\nExec=\"/opt/hex\" quit\n";
        assert_eq!(
            entry_names(entry),
            "[Desktop Entry]\nName=Hexium\nIcon=anomaly.hex\nExec=\"/opt/hex\"\n\n[Desktop Action quit]\nName=Quit Hexium\nExec=\"/opt/hex\" quit\n"
        );
        assert_eq!(entry_names(&entry_names(entry)), entry_names(entry));
    }
}
