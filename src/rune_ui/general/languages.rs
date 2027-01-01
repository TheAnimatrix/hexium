//! Hexium: General › Languages, in place of the language menu while a model
//! that chooses among languages runs (TinyASR, Indic-Transcribe-Flex). Each
//! language the person speaks is a chip, and the + adds another from a search.
//! One is the language dictation is told, several are what Auto chooses
//! among, and none is any language.

use rune::{Align, El, ScrollSpec, Side, TextEdit, Tx, col, el, row, text};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, TextInput};
use rune_theme_opencode::icons::PLUS;

use super::super::controls::{DESCRIPTION, Highlight, Paint, icon_row};
use super::super::icons::LANGUAGES;
use super::super::lists::remove_button;
use super::super::{Request, Ui};
use crate::desktop::i18n::{tr, tr_fill};
use crate::transcription::models::{
    self as transcription_models, AUTO_LANGUAGE, ModelRef, TranscriptionSelection, language_name,
};
use crate::transcription::spoken_languages;

const ROW: &str = "transcription-language";
const ADD: &str = "add-language";
const CHIPS_WIDTH: f32 = 320.0;
const SEARCH_WIDTH: f32 = 240.0;
const RESULT_HEIGHT: f32 = 28.0;
/// Eight of them, however many are found: a popover that changed its height
/// while typing could jump to the other side of the +.
const RESULTS_HEIGHT: f32 = 8.0 * RESULT_HEIGHT;

/// Names people search for that Hex writes another way.
const ALSO_CALLED: &[(&str, &str)] = &[("bn", "Bengali"), ("or", "Oriya"), ("fa", "Farsi")];

#[derive(Default)]
pub(in crate::rune_ui) struct LanguageField {
    open: bool,
    search: TextEdit,
    highlight: Highlight,
    /// The selection the picked languages replace, while the model still
    /// loads for them.
    replacing: Option<TranscriptionSelection>,
}

impl LanguageField {
    /// The model loaded, or didn't: what is saved shows again.
    pub(in crate::rune_ui) fn prepared(&mut self) {
        self.replacing = None;
    }
}

/// The selected model, when it chooses among languages.
fn model(ui: &Ui) -> Option<ModelRef> {
    let model = transcription_models::definition(ui.settings.transcription.model);
    model.chooses_among_languages().then_some(model)
}

/// The languages the model offers, by name.
fn offered(model: &ModelRef) -> Vec<&'static str> {
    let mut codes = transcription_models::menu_order(&model.language_choices());
    codes.retain(|code| *code != AUTO_LANGUAGE);
    codes
}

/// The chips, in the order they were added. None is any language.
fn chosen(ui: &Ui, model: &ModelRef) -> Vec<&'static str> {
    let selection = &ui.settings.transcription;
    let loading = ui.languages.replacing.as_ref() == Some(selection);
    let languages = if loading || selection.language == AUTO_LANGUAGE {
        &ui.settings.spoken_languages[..]
    } else {
        // The model or the command line can choose one without the list.
        std::slice::from_ref(&selection.language)
    };
    spoken_languages::of(languages, &offered(model))
}

/// The languages `query` finds that aren't chosen, best match first.
fn found(ui: &Ui, model: &ModelRef, query: &str) -> Vec<&'static str> {
    let query = query.trim().to_lowercase();
    let chosen = chosen(ui, model);
    let rank = |code: &str| {
        let also = ALSO_CALLED.iter().filter(|(known, _)| *known == code);
        std::iter::once(language_name(code))
            .chain(also.map(|(_, name)| *name))
            .filter_map(|name| name.to_lowercase().find(&query))
            .min()
    };
    let mut found: Vec<_> = offered(model)
        .into_iter()
        .filter(|code| !chosen.contains(code))
        .filter_map(|code| Some((rank(code)?.min(1), code)))
        .collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, code)| code).collect()
}

/// Saves `languages` and, when that changes what the model runs on, loads it
/// again, downloading what a new language needs.
fn save(ui: &mut Ui, languages: Vec<&'static str>) {
    let Some(model) = model(ui) else { return };
    let language = match languages[..] {
        [only] => only,
        _ => AUTO_LANGUAGE,
    };
    let languages: Vec<String> = languages.iter().map(|code| (*code).to_owned()).collect();
    ui.picker.forget_fallback();
    if ui.settings.spoken_languages != languages
        && !ui.update(|settings| settings.spoken_languages = languages)
    {
        return;
    }
    let selection = ui.settings.transcription.clone();
    let changes = selection.language != language;
    // One still loading for the languages before these must not win.
    let loading = ui.languages.replacing.take().as_ref() == Some(&selection);
    if changes || loading || !ui.picker.ready(&model, language) {
        ui.send(Request::ChooseModel {
            model: selection.model,
            language: language.to_owned(),
        });
        ui.languages.replacing = Some(selection);
    }
}

fn add(ui: &mut Ui, code: &'static str) {
    let Some(model) = model(ui) else { return };
    let mut languages = chosen(ui, &model);
    if !languages.contains(&code) {
        languages.push(code);
        save(ui, languages);
    }
    // It stays open for the next one.
    ui.languages.search = TextEdit::default();
    ui.languages.search.focused = true;
    ui.languages.highlight = Highlight::default();
}

fn remove(ui: &mut Ui, code: &str) {
    let Some(model) = model(ui) else { return };
    let mut languages = chosen(ui, &model);
    languages.retain(|known| *known != code);
    save(ui, languages);
}

fn toggle(ui: &mut Ui) {
    ui.languages.open = !ui.languages.open;
    ui.languages.search = TextEdit::default();
    ui.languages.search.focused = ui.languages.open;
    ui.languages.highlight = Highlight::default();
}

fn close(ui: &mut Ui) {
    if ui.languages.open {
        toggle(ui);
    }
}

/// The row, or None for a model that is told one language or hears it alone.
pub(super) fn row_for(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> Option<El> {
    let model = model(ui)?;
    let chosen = chosen(ui, &model);
    let mut chips = row()
        .key("languages")
        .gap(4.0)
        .center_y()
        .justify_end()
        .flex_wrap()
        .max_w(CHIPS_WIDTH);
    for &code in &chosen {
        chips = chips.child(chip(p, code));
    }
    if chosen.is_empty() {
        chips = chips.child(
            text(tr("Any language"))
                .key("any-language")
                .font(p.k.ty.ui_medium)
                .color(p.muted())
                .pr(4.0),
        );
    }
    chips = chips.child(
        IconButton::new(&PLUS)
            .variant(IconButtonVariant::Neutral)
            .control_size(ControlSize::Small)
            .label(tr("Add a language"))
            .on_press(toggle)
            .build(p.k)
            .key(ADD),
    );
    if ui.languages.open {
        search(ui, p, &model, layer);
    }
    let note = super::super::picker::fallback_note(ui);
    let hint = (chosen.is_empty())
        .then(|| tr("Add the ones you speak, so Hex listens only for those").to_owned());
    Some(icon_row(
        p,
        ROW,
        &LANGUAGES,
        tr("Languages"),
        note.or(hint).as_deref(),
        chips,
    ))
}

fn chip(p: Paint, code: &'static str) -> El {
    row()
        .key(format!("language-{code}"))
        .h(24.0)
        .pl(8.0)
        .gap(2.0)
        .center_y()
        .radius(p.k.radius.sm)
        .fill(p.k.c.layer_02)
        .child(
            text(language_name(code).to_owned())
                .key("name")
                .font(p.k.ty.small_medium)
                .color(p.text()),
        )
        .child(remove_button(p, ControlSize::Small, move |ui: &mut Ui| {
            remove(ui, code);
        }))
}

/// The search and what it finds, floating under the +. Enter or a click adds
/// a language; a click outside or Escape closes it.
fn search(ui: &Ui, p: Paint, model: &ModelRef, layer: &mut Vec<El>) {
    let query = ui.languages.search.text.clone();
    let results = found(ui, model, &query);
    let highlighted = ui.languages.highlight.index(&query, results.len());
    let field = TextInput::new(&ui.languages.search)
        .placeholder(tr("Add a language"))
        .leading_icon(p.k.glyph.search)
        .width(None)
        .on_edit(|ui: &mut Ui| &mut ui.languages.search)
        .on_key(|ui: &mut Ui, event: &rune::KeyEvent, _: &mut Tx| {
            let Some(model) = self::model(ui) else {
                return false;
            };
            let query = ui.languages.search.text.clone();
            let count = found(ui, &model, &query).len();
            ui.languages.highlight.key(&event.key, &query, count)
        })
        .on_submit(|ui: &mut Ui, _: &mut Tx| {
            let Some(model) = self::model(ui) else { return };
            let query = ui.languages.search.text.clone();
            let results = found(ui, &model, &query);
            if let Some(index) = ui.languages.highlight.index(&query, results.len()) {
                add(ui, results[index]);
            }
        })
        .build(p.k)
        .key("language-search");
    let c = &p.k.c;
    let mut list = col().key("language-results");
    for (index, &code) in results.iter().enumerate() {
        let fill = if highlighted == Some(index) {
            c.hover
        } else {
            rune::Color::TRANSPARENT
        };
        list = list.child(
            row()
                .key(format!("add-{code}"))
                .h(RESULT_HEIGHT)
                .px(8.0)
                .center_y()
                .radius(p.k.radius.sm)
                .fill(fill)
                .hover(c.hover)
                .press(c.pressed)
                .role("button")
                .label(language_name(code).to_owned())
                .on_press(move |ui: &mut Ui| add(ui, code))
                .child(
                    text(language_name(code).to_owned())
                        .key("name")
                        .font(p.k.ty.ui)
                        .color(p.text())
                        .truncate(),
                ),
        );
    }
    if results.is_empty() {
        list = list.child(
            text(tr_fill("No languages match \"{}\".", query.trim()))
                .key("no-languages")
                .font(DESCRIPTION)
                .color(p.muted())
                .px(8.0)
                .py(4.0)
                .wrap(),
        );
    }
    let mut popover = col()
        .key("language-picker")
        .role("dialog")
        .label(tr("Add a language"))
        .focus_return(ADD)
        .modal(true, close)
        .w(SEARCH_WIDTH)
        .shrink()
        .min_h(0.0)
        .padding(8.0)
        .gap(4.0)
        .radius(p.k.radius.md)
        .fill(c.layer_01)
        .child(field)
        .child(
            col()
                .key("viewport")
                .shrink()
                .min_h(0.0)
                .h(RESULTS_HEIGHT)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(list),
        )
        .anchored_fit(ADD, Side::Bottom, Align::End, 4.0);
    for shadow in &p.k.elevation.floating {
        popover = popover.box_shadow(*shadow);
    }
    layer.push(
        el().key("language-picker-scrim")
            .role("none")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .on_press(close),
    );
    layer.push(popover);
}

/// TinyASR in use on `languages`, with the search open on `query`.
pub(in crate::rune_ui) fn fixture(ui: &mut Ui, languages: &[&str], query: Option<&str>) {
    super::super::picker::tinyasr_fixture(ui);
    super::super::picker::close(ui);
    ui.settings.spoken_languages = languages.iter().map(|code| (*code).to_owned()).collect();
    if let Some(query) = query {
        ui.languages.open = true;
        ui.languages.search = TextEdit::new(query.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_settings::AppSettings;
    use crate::rune_ui::{Service, offscreen, view};
    use crate::transcription::models::TranscriptionModelId;
    use rune::text::TextSystem;
    use rune::{Env, Key, KeyEvent, Mods, Runtime};

    fn general(languages: &[&str]) -> Runtime<Ui> {
        sized(languages, (980.0, 760.0))
    }

    fn sized(languages: &[&str], size: (f32, f32)) -> Runtime<Ui> {
        let mut ui = Ui::with(AppSettings::default(), Service::Fixture(Vec::new()));
        fixture(&mut ui, languages, None);
        let text = TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES);
        let mut rt = offscreen::runtime(ui, view, size, Env::new(true, 2.0), text);
        settle(&mut rt);
        rt
    }

    fn settle(rt: &mut Runtime<Ui>) {
        rt.settle_all();
        rt.frame(0.0);
    }

    fn tap(rt: &mut Runtime<Ui>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    fn press(rt: &mut Runtime<Ui>, key: Key) {
        let mods = Mods::default();
        rt.key(KeyEvent { key, mods });
        settle(rt);
    }

    /// The languages asked for so far, and forgets them.
    fn asked(rt: &mut Runtime<Ui>) -> Vec<String> {
        let Service::Fixture(sent) = &mut rt.state.service else {
            panic!("fixtures never reach a host");
        };
        let asked = sent.drain(..).filter_map(|request| match request {
            Request::ChooseModel { model, language } => {
                assert_eq!(model, TranscriptionModelId::TinyAsr);
                Some(language)
            }
            _ => None,
        });
        asked.collect()
    }

    fn chips(rt: &Runtime<Ui>) -> Vec<&'static str> {
        chosen(&rt.state, &model(&rt.state).unwrap())
    }

    /// What the host does once the model loaded on `language`.
    fn loaded(rt: &mut Runtime<Ui>, language: &str) {
        rt.state.settings.transcription.language = language.into();
        rt.state.languages.prepared();
        settle(rt);
    }

    #[test]
    fn typing_and_enter_adds_one_language_after_another() {
        let mut rt = general(&[]);
        assert!(rt.find("any-language").is_some());
        tap(&mut rt, ADD);
        rt.paste("engl");
        settle(&mut rt);
        press(&mut rt, Key::Enter);
        assert_eq!(chips(&rt), ["en"]);
        assert_eq!(asked(&mut rt), ["en"]);

        // Before English has loaded: Auto must be asked for again, or the
        // model lands on English alone.
        assert_eq!(rt.state.languages.search.text, "");
        rt.paste("telugu");
        settle(&mut rt);
        press(&mut rt, Key::Enter);
        assert_eq!(chips(&rt), ["en", "te"]);
        assert_eq!(asked(&mut rt), ["auto"]);
        loaded(&mut rt, "auto");
        assert_eq!(chips(&rt), ["en", "te"]);
        assert_eq!(rt.state.settings.spoken_languages, ["en", "te"]);

        // A third only changes the list: the model is already on Auto.
        rt.paste("tamil");
        settle(&mut rt);
        press(&mut rt, Key::Enter);
        assert_eq!(chips(&rt), ["en", "te", "ta"]);
        assert!(asked(&mut rt).is_empty());

        press(&mut rt, Key::Escape);
        assert!(rt.find("language-search").is_none());
    }

    #[test]
    fn removing_down_to_one_language_tells_the_model_that_one() {
        let mut rt = general(&["en", "te"]);
        tap(&mut rt, "language-en/remove");
        assert_eq!(chips(&rt), ["te"]);
        assert_eq!(asked(&mut rt), ["te"]);
        loaded(&mut rt, "te");
        assert_eq!(chips(&rt), ["te"]);

        tap(&mut rt, "language-te/remove");
        assert!(chips(&rt).is_empty());
        assert_eq!(asked(&mut rt), ["auto"]);
        loaded(&mut rt, "auto");
        assert!(rt.find("any-language").is_some());
    }

    #[test]
    fn a_model_that_did_not_load_leaves_the_language_in_use() {
        let mut rt = general(&["te"]);
        loaded(&mut rt, "te");
        rt.update(|ui, _| add(ui, "en"));
        settle(&mut rt);
        assert_eq!(chips(&rt), ["te", "en"]);
        rt.state.languages.prepared();
        assert_eq!(chips(&rt), ["te"]);
    }

    #[test]
    fn the_search_finds_other_names_and_skips_chosen_languages() {
        let ui = &general(&["te"]).state;
        let model = model(ui).unwrap();
        let find = |query| found(ui, &model, query);
        assert!(find("telugu").is_empty());
        assert_eq!(find("bengali"), ["bn"]);
        assert_eq!(find("Oriya"), ["or"]);
        // Names that start with it come first.
        assert_eq!(find(" eng "), ["en", "bn"]);
        assert_eq!(find("ma")[0], "mk");
        assert!(find("").len() > 60 && !find("").contains(&AUTO_LANGUAGE));
    }

    #[test]
    fn the_search_stays_in_place_while_typing() {
        // The least a window can be.
        let mut rt = sized(&["en"], (860.0, 560.0));
        tap(&mut rt, ADD);
        let place = rt.find("language-search").unwrap();
        for letters in ["t", "e", "zz"] {
            rt.paste(letters);
            settle(&mut rt);
            assert_eq!(rt.find("language-search").unwrap(), place);
        }
        assert!(rt.find("no-languages").is_some());
    }

    #[test]
    fn only_models_that_choose_among_languages_show_the_field() {
        let mut rt = general(&["en"]);
        assert!(rt.find(ADD).is_some());
        rt.state.settings.transcription = TranscriptionSelection {
            model: TranscriptionModelId::ParakeetUnifiedEnglish,
            language: "en".into(),
        };
        settle(&mut rt);
        assert!(rt.find(ADD).is_none() && rt.find("transcription-language").is_some());
    }
}
