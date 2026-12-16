//! Two-language text (Korean / English) for engine messages and reports.
//!
//! Engine messages (warnings, per-file errors) are produced in both languages at
//! once, so the UI can switch language instantly, even for results already on
//! screen, without re-running a comparison.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Ko,
    En,
}

impl Lang {
    /// `ko`, `ko-KR`, `ko_KR.UTF-8` → Korean; anything else → English.
    pub fn from_tag(tag: &str) -> Lang {
        let t = tag.trim().to_ascii_lowercase();
        if t == "ko" || t.starts_with("ko-") || t.starts_with("ko_") || t.starts_with("ko.") { Lang::Ko } else { Lang::En }
    }

    /// Language from the usual POSIX locale variables (LC_ALL, LC_MESSAGES, LANG).
    pub fn from_env() -> Lang {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|k| std::env::var(k).ok())
            .find(|v| !v.is_empty())
            .map(|v| Lang::from_tag(&v))
            .unwrap_or(Lang::En)
    }
}

/// A message in both languages (`{ "ko": …, "en": … }` in JSON).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Text {
    pub ko: String,
    pub en: String,
}

impl Text {
    pub fn new(ko: impl Into<String>, en: impl Into<String>) -> Self {
        Self { ko: ko.into(), en: en.into() }
    }

    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::Ko => &self.ko,
            Lang::En => &self.en,
        }
    }
}

impl std::fmt::Display for Text {
    /// Display is English: it is what library users and logs get by default.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.en)
    }
}

/// `tx!("한국어 {x}", "English {x}")`: both templates capture the same variables.
#[macro_export]
macro_rules! tx {
    ($ko:literal, $en:literal $(,)?) => {
        $crate::i18n::Text::new(format!($ko), format!($en))
    };
}
