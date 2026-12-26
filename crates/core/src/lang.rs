// SPDX-License-Identifier: Apache-2.0
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    En,
    /// European Portuguese.
    Pt,
    /// Brazilian Portuguese.
    Br,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::En, Lang::Pt, Lang::Br, Lang::Es];

    /// The key used in content files and saves.
    pub fn key(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Pt => "pt",
            Lang::Br => "br",
            Lang::Es => "es",
        }
    }

    /// The BCP 47 tag, for screen readers and hyphenation.
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Pt => "pt-PT",
            Lang::Br => "pt-BR",
            Lang::Es => "es",
        }
    }

    /// The language's name in itself.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Pt => "Português (Portugal)",
            Lang::Br => "Português (Brasil)",
            Lang::Es => "Español",
        }
    }

    pub fn from_key(key: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.key() == key)
    }

    /// Articles that may be left out of, or added to, a single noun.
    pub(crate) fn articles(self) -> &'static [&'static str] {
        match self {
            Lang::En => &["the", "a", "an"],
            Lang::Pt | Lang::Br => &["o", "a", "os", "as", "um", "uma", "uns", "umas"],
            Lang::Es => &["el", "la", "los", "las", "un", "una", "unos", "unas"],
        }
    }
}

/// The language spoken and the language learned. They always differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Direction {
    from: Lang,
    to: Lang,
}

impl Direction {
    pub fn new(from: Lang, to: Lang) -> Option<Direction> {
        (from != to).then_some(Direction { from, to })
    }

    pub const DEFAULT: Direction = Direction { from: Lang::En, to: Lang::Pt };

    /// The key of a journey in the save, such as `en-pt`.
    pub fn key(self) -> String {
        format!("{}-{}", self.from.key(), self.to.key())
    }

    pub fn from(self) -> Lang {
        self.from
    }

    pub fn to(self) -> Lang {
        self.to
    }

    pub fn all() -> impl Iterator<Item = Direction> {
        Lang::ALL.into_iter().flat_map(|from| Lang::ALL.into_iter().filter_map(move |to| Direction::new(from, to)))
    }

    /// Between the two kinds of Portuguese only the differences are taught.
    pub fn is_contrast(self) -> bool {
        matches!((self.from, self.to), (Lang::Pt, Lang::Br) | (Lang::Br, Lang::Pt))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_twelve_directions() {
        assert_eq!(Direction::all().count(), 12);
        assert_eq!(Direction::all().filter(|d| d.is_contrast()).count(), 2);
        assert!(Direction::new(Lang::Es, Lang::Es).is_none());
    }

    #[test]
    fn keys_round_trip() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_key(lang.key()), Some(lang));
            assert_eq!(serde_json::to_string(&lang).unwrap(), format!("\"{}\"", lang.key()));
        }
    }
}
