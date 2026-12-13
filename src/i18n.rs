//! Interface language, shared by the PC side, the tablet and the editor.
//!
//! Every language has its own `i18n/<lang>.json`, mapping keys like `"mixer.title"` to text. A key missing in a
//! language falls back to Spanish (`es.json`, the complete one), then to the key itself. `deck.json` picks the
//! language with `"lang": "es" | "en"`; without it (or with `"auto"`) the deck follows the Windows display language.
//!
//! - `GET /i18n.js` → `web/i18n.js` with the chosen language and its dictionary prepended; every page loads it.
//! - `tr("key")` / `tr_with("key", &[x])` (`{0}`, `{1}`… in the text) → the same lookup for messages built in Rust.
//!
//! To add a language: copy `i18n/en.json` to `i18n/<code>.json`, translate the values, add it to `DICTS` and
//! to the language `<select>` in `web/editor.html`.

use serde_json::{Map, Value};
use std::fmt::Display;
use std::sync::OnceLock;

const JS: &str = include_str!("../web/i18n.js");
/// Every language; the first (Spanish) is complete and the fallback for the rest.
const DICTS: [(&str, &str); 2] =
    [("es", include_str!("../i18n/es.json")), ("en", include_str!("../i18n/en.json"))];

/// Active language code: one of `DICTS`.
pub fn lang() -> &'static str {
    let chosen = super::deck().ok().and_then(|d| d["lang"].as_str().map(str::to_owned));
    chosen.and_then(|code| DICTS.iter().find(|(c, _)| *c == code).map(|(c, _)| *c)).unwrap_or_else(system)
}

/// Windows display language: Spanish if it is Spanish, English otherwise.
#[cfg(windows)]
fn system() -> &'static str {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // SAFETY: takes nothing and returns a plain LANGID.
    let id = unsafe { GetUserDefaultUILanguage() };
    if id & 0x3FF == 0x0A { "es" } else { "en" } // primary language 0x0A = Spanish
}

#[cfg(not(windows))]
fn system() -> &'static str {
    if std::env::var("LANG").is_ok_and(|l| l.starts_with("es")) { "es" } else { "en" }
}

/// `code`'s dictionary with Spanish filling its gaps.
fn dict(code: &str) -> &'static Map<String, Value> {
    static PARSED: OnceLock<Vec<(&str, Map<String, Value>)>> = OnceLock::new();
    let all = PARSED.get_or_init(|| {
        let parse = |txt: &str| serde_json::from_str::<Map<String, Value>>(txt).unwrap_or_default();
        let es = parse(DICTS[0].1);
        DICTS.iter().map(|(c, txt)| (*c, es.clone().into_iter().chain(parse(txt)).collect())).collect()
    });
    all.iter().find(|(c, _)| *c == code).map_or(&all[0].1, |(_, d)| d)
}

/// `key`'s text in the active language.
pub fn tr(key: &str) -> String {
    dict(lang()).get(key).and_then(Value::as_str).unwrap_or(key).to_owned()
}

/// `tr` with `{0}`, `{1}`… filled in.
pub fn tr_with(key: &str, args: &[&dyn Display]) -> String {
    args.iter().enumerate().fold(tr(key), |s, (i, a)| s.replace(&format!("{{{i}}}"), &a.to_string()))
}

/// Body of `GET /i18n.js`.
pub fn script() -> String {
    let code = lang();
    let dict = serde_json::to_string(dict(code)).unwrap_or_default();
    format!("window.LANG = \"{code}\";\nwindow.I18N = {dict};\n{JS}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// String literals passed to `t("…")` (JS) or `tr("…")` / `tr_with("…")` (Rust) in `src`.
    fn keys(src: &str) -> Vec<&str> {
        let mut out = Vec::new();
        for call in ["t(\"", "tr(\"", "tr_with(\""] {
            for (at, _) in src.match_indices(call) {
                let before = src[..at].chars().next_back().unwrap_or(' ');
                if before.is_alphanumeric() || before == '_' || before == '.' {
                    continue; // e.g. `split("` or `x.t("`
                }
                let rest = &src[at + call.len()..];
                if let Some(end) = rest.find('"') {
                    out.push(&rest[..end]);
                }
            }
        }
        out
    }

    #[test]
    fn every_language_should_have_the_same_keys_as_spanish() {
        let keys_of = |txt: &str| {
            let d: Map<String, Value> = serde_json::from_str(txt).expect("i18n/*.json is a valid JSON object");
            d.into_iter().map(|(k, _)| k).collect::<std::collections::BTreeSet<_>>()
        };
        let es = keys_of(DICTS[0].1);
        for (code, txt) in &DICTS[1..] {
            let other = keys_of(txt);
            let missing: Vec<_> = es.difference(&other).collect();
            let stale: Vec<_> = other.difference(&es).collect();
            assert!(missing.is_empty() && stale.is_empty(), "i18n/{code}.json: missing {missing:#?}, not in es {stale:#?}");
        }
    }

    #[test]
    fn every_key_used_in_code_should_exist() {
        let es: Value = serde_json::from_str(DICTS[0].1).expect("i18n/es.json is valid JSON");
        let sources = [
            include_str!("../web/index.html"), include_str!("../web/editor.html"), include_str!("../web/mixer.html"),
            include_str!("../web/radios.html"), include_str!("../web/ghub.html"), include_str!("../web/lol.html"),
            include_str!("main.rs"), include_str!("editor.rs"), include_str!("discord.rs"), include_str!("ghub.rs"),
            include_str!("lol.rs"), include_str!("mixer.rs"), include_str!("radios.rs"),
        ];
        let missing: Vec<&str> =
            sources.iter().flat_map(|s| keys(s)).filter(|k| !k.is_empty() && es[*k].as_str().is_none()).collect();
        assert!(missing.is_empty(), "missing in i18n/es.json: {missing:#?}");
    }

    #[test]
    fn tr_with_should_fill_placeholders_in_order() {
        assert_eq!(tr_with("{0} y {1}", &[&1, &"b"]), "1 y b"); // unknown key: shown as is
    }
}
