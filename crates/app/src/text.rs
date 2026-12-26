// SPDX-License-Identifier: Apache-2.0
//! Interface texts in the language the player speaks.

use crate::state::App;
use dioxus::prelude::*;
use falatide_core::{content::interface, Lang};

pub fn tr(key: &str) -> &'static str {
    let app = use_context::<App>();
    let lang = app.save.read().settings.from;
    say(key, lang)
}

pub fn say(key: &str, lang: Lang) -> &'static str {
    let text = interface(key, lang);
    debug_assert!(text.is_some(), "no interface text for {key}");
    text.unwrap_or_default()
}

/// Fills `{name}` in a text.
pub fn fill(text: &str, name: &str, value: impl ToString) -> String {
    text.replace(&format!("{{{name}}}"), &value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key written in the source exists.
    #[test]
    fn all_keys_have_texts() {
        fn visit(dir: &std::path::Path, seen: &mut usize) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    visit(&path, seen);
                    continue;
                }
                let source = std::fs::read_to_string(&path).unwrap();
                for part in source.split("tr(\"").skip(1) {
                    let key = part.split('"').next().unwrap();
                    assert!(interface(key, Lang::En).is_some(), "{}: {key}", path.display());
                    *seen += 1;
                }
            }
        }
        let mut seen = 0;
        visit(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")), &mut seen);
        assert!(seen > 20);
    }
}
