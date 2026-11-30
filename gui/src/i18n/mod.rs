//! Minimal UI localization. Source texts are English; each language is a table that maps
//! a source text to its translation, and a missing entry falls back to the source text.
//!
//! To add a language: create `xx.rs` with `PHRASES`/`WORDS`, add a `Lang` variant and a
//! `pack()` arm below, then add one `MenuItem` for it in main.slint.

use std::{
    collections::HashMap,
    fmt::Display,
    sync::{
        OnceLock,
        atomic::{AtomicU8, Ordering},
    },
};

mod en;
mod ru;

/// Translates a template and fills its `{}` placeholders (format specs must be applied to
/// the arguments beforehand, e.g. `format!("{:.2}", x)`).
macro_rules! trf {
    ($template:expr $(, $arg:expr)* $(,)?) => {
        $crate::i18n::fill(
            $crate::i18n::tr($template),
            &[$(&$arg as &dyn ::std::fmt::Display),*],
        )
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Ru];

    /// Stable code stored in the user settings and used by the menu.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|lang| lang.code() == code)
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(Lang::En as u8);

pub fn lang() -> Lang {
    let value = CURRENT.load(Ordering::Relaxed);
    Lang::ALL
        .into_iter()
        .find(|lang| *lang as u8 == value)
        .unwrap_or(Lang::En)
}

pub fn set_lang(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

struct Pack {
    /// Whole strings: UI captions, labels of report lines, message templates.
    phrases: HashMap<&'static str, &'static str>,
    /// Fragments inside values and composed labels, replaced as whole words.
    /// Sorted longest first so that "Wheat Farm" wins over "Wheat".
    words: Vec<(&'static str, &'static str)>,
}

impl Pack {
    fn new(
        phrases: &[(&'static str, &'static str)],
        words: &[(&'static str, &'static str)],
    ) -> Self {
        let mut words = words.to_vec();
        words.sort_by_key(|(from, _)| std::cmp::Reverse(from.len()));
        Self {
            phrases: phrases.iter().copied().collect(),
            words,
        }
    }

    fn replace_words(&self, text: &str) -> String {
        self.words
            .iter()
            .fold(text.to_string(), |acc, (from, to)| replace_bounded(&acc, from, to))
    }
}

fn pack(lang: Lang) -> &'static Pack {
    static EN: OnceLock<Pack> = OnceLock::new();
    static RU: OnceLock<Pack> = OnceLock::new();
    match lang {
        Lang::En => EN.get_or_init(|| Pack::new(en::PHRASES, en::WORDS)),
        Lang::Ru => RU.get_or_init(|| Pack::new(ru::PHRASES, ru::WORDS)),
    }
}

/// Translates a static source text.
pub fn tr(key: &'static str) -> &'static str {
    pack(lang()).phrases.get(key).copied().unwrap_or(key)
}

/// Same as `tr` for strings that are not `'static` (file names pass through unchanged).
pub fn tr_owned(key: &str) -> String {
    pack(lang())
        .phrases
        .get(key)
        .map_or_else(|| key.to_string(), |value| (*value).to_string())
}

/// Substitutes `{}` placeholders one by one.
pub fn fill(template: &str, args: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut args = args.iter();
    for (index, part) in template.split("{}").enumerate() {
        if index > 0 {
            match args.next() {
                Some(arg) => out.push_str(&arg.to_string()),
                None => out.push_str("{}"),
            }
        }
        out.push_str(part);
    }
    out
}

/// Localizes a finished multi-line report. Each line is `Label: value`, optionally with
/// several `|`-separated parts; labels come from the phrase table, the rest from words.
pub fn translate_text(text: &str) -> String {
    let pack = pack(lang());
    text.split('\n')
        .map(|line| translate_line(pack, line))
        .collect::<Vec<_>>()
        .join("\n")
}

fn translate_line(pack: &Pack, line: &str) -> String {
    if let Some(value) = pack.phrases.get(line) {
        return (*value).to_string();
    }
    line.split(" | ")
        .map(|segment| translate_segment(pack, segment))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn translate_segment(pack: &Pack, segment: &str) -> String {
    if let Some(value) = pack.phrases.get(segment) {
        return (*value).to_string();
    }
    match segment.split_once(": ") {
        Some((label, value)) => {
            let label = pack
                .phrases
                .get(label)
                .map_or_else(|| pack.replace_words(label), |value| (*value).to_string());
            format!("{}: {}", label, pack.replace_words(value))
        }
        None => pack.replace_words(segment),
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Replaces `from` only where it is not glued to other letters or digits.
fn replace_bounded(text: &str, from: &str, to: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find(from) {
        let (head, tail) = rest.split_at(pos);
        let tail = &tail[from.len()..];
        let before = head
            .chars()
            .next_back()
            .or_else(|| result.chars().next_back());
        let after = tail.chars().next();
        result.push_str(head);
        let whole_word = !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char);
        result.push_str(if whole_word { to } else { from });
        rest = tail;
    }
    result.push_str(rest);
    result
}
