//! Hexium: the languages the person speaks, from General › Languages. With a
//! model Hex finds the language for (TinyASR, Indic-Transcribe-Flex), Auto
//! chooses among these instead of every language the model knows.

use std::sync::RwLock;

use color_eyre::eyre::{Result, eyre};

use super::languages::{all, language_name};
use super::models::AUTO_LANGUAGE;
use crate::app_settings::AppSettings;

static CHOSEN: RwLock<Vec<String>> = RwLock::new(Vec::new());

/// Applies the saved languages to dictations from now on.
pub(crate) fn apply(settings: &AppSettings) {
    *CHOSEN.write().unwrap_or_else(|error| error.into_inner()) = settings.spoken_languages.clone();
    super::tiny_asr::set_chosen(&settings.transcription_recents);
}

/// The chosen ones of `known`, in the order they were added. All of `known`
/// when none is chosen or the model knows none of them.
pub(crate) fn among<'a>(known: &[&'a str]) -> Vec<&'a str> {
    let chosen = CHOSEN.read().unwrap_or_else(|error| error.into_inner());
    let of = of(&chosen, known);
    if of.is_empty() { known.to_vec() } else { of }
}

/// The ones of `known` that `chosen` names, in its order.
pub(crate) fn of<'a>(chosen: &[String], known: &[&'a str]) -> Vec<&'a str> {
    let mut of = Vec::new();
    for language in chosen {
        if let Some(code) = known.iter().find(|code| *code == language)
            && !of.contains(code)
        {
            of.push(*code);
        }
    }
    of
}

/// Codes or names with commas between them (`en, Telugu`), or a JSON list of
/// them. Empty or `auto` is any language.
pub(crate) fn parse(text: &str) -> Result<Vec<String>> {
    let text = text.trim();
    let named: Vec<String> = if text.starts_with('[') {
        serde_json::from_str(text)?
    } else {
        text.split(',').map(str::to_owned).collect()
    };
    let mut languages = Vec::new();
    for name in named.iter().map(|name| name.trim()) {
        if name.is_empty() || name.eq_ignore_ascii_case(AUTO_LANGUAGE) {
            continue;
        }
        let code = all()
            .find(|code| {
                name.eq_ignore_ascii_case(code) || name.eq_ignore_ascii_case(language_name(code))
            })
            .ok_or_else(|| eyre!("unknown language: {name}"))?;
        if !languages.iter().any(|known| known == code) {
            languages.push(code.to_owned());
        }
    }
    Ok(languages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chosen_languages_a_model_knows_keep_their_order() {
        let chosen = ["te", "xx", "en", "te"].map(str::to_owned);
        assert_eq!(of(&chosen, &["en", "hi", "te"]), ["te", "en"]);
        assert!(of(&chosen, &["hi"]).is_empty());
    }

    #[test]
    fn languages_are_read_by_code_or_name() {
        for text in ["te, en", "Telugu,English", r#"["te", "english", "te"]"#] {
            assert_eq!(parse(text).unwrap(), ["te", "en"]);
        }
        for text in ["", "auto", "[]"] {
            assert!(parse(text).unwrap().is_empty());
        }
        assert!(parse("te, klingon").is_err());
    }
}
