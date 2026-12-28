//! Application-wide language for the single Tauri window and its worker threads.
use std::fmt::{Debug, Display};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Language {
    En,
    De,
    Zh,
}

fn parse(locale: &str) -> Language {
    match locale
        .split(['-', '_', '.'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "de" => Language::De,
        "zh" => Language::Zh,
        _ => Language::En,
    }
}

// Standalone CLI tools have no WebView to supply a preference.
static LANGUAGE: LazyLock<AtomicU8> = LazyLock::new(|| {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    AtomicU8::new(parse(&locale) as u8)
});

#[tauri::command]
pub fn set_language(language: String) {
    LANGUAGE.store(parse(&language) as u8, Ordering::Relaxed);
}

fn current() -> Language {
    match LANGUAGE.load(Ordering::Relaxed) {
        id if id == Language::De as u8 => Language::De,
        id if id == Language::Zh as u8 => Language::Zh,
        _ => Language::En,
    }
}

// Keep each translation next to its siblings. Rust checks every format string.
macro_rules! message {
    ($name:ident, $en:literal, $de:literal, $zh:literal) => {
        pub fn $name() -> &'static str {
            match current() {
                Language::En => $en,
                Language::De => $de,
                Language::Zh => $zh,
            }
        }
    };
    ($name:ident($($arg:ident: $ty:ty),+ $(,)?), $en:literal, $de:literal, $zh:literal) => {
        pub fn $name($($arg: $ty),+) -> String {
            match current() {
                Language::En => format!($en, $($arg),+),
                Language::De => format!($de, $($arg),+),
                Language::Zh => format!($zh, $($arg),+),
            }
        }
    };
}

mod cli;
pub use cli::*;
mod bluetooth;
pub use bluetooth::*;
mod picker;
pub use picker::*;
mod commands;
pub use commands::*;
mod protocol;
pub use protocol::*;
mod quickapp;
pub use quickapp::*;
mod watchface;
pub use watchface::*;
mod storage;
pub use storage::*;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regional_locales_and_fallback() {
        assert_eq!(parse("de_AT.UTF-8"), Language::De);
        assert_eq!(parse("ZH-Hant"), Language::Zh);
        assert_eq!(parse("fr"), Language::En);
        assert_eq!(parse(""), Language::En);
    }
}
