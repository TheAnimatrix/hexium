use super::catalog::PACKS;
use super::*;

const LEGACY: &[&str] = &[
    "tinyasr_ta_te_kn_ml",
    "tinyasr_hi_mr_ur",
    "tinyasr_gu_bn_pa_si_or_as",
    "tinyasr_bn",
    "tinyasr_en_es_it_pt",
];

#[test]
fn the_catalog_names_every_language_once() {
    let packed: Vec<&str> = PACKS
        .iter()
        .flat_map(|pack| pack.languages.iter().map(|(code, _)| *code))
        .collect();
    assert_eq!(packed, LANGUAGES);
    assert_eq!(LANGUAGES.len(), 75);
    let choices = MODEL.language_choices();
    for (index, code) in LANGUAGES.iter().enumerate() {
        assert!(!LANGUAGES[..index].contains(code), "{code} is listed twice");
        assert!(models::is_known_language(code), "{code} has no name");
        assert!(choices.contains(code));
        assert_ne!(models::language_name(code), *code);
    }
    for code in READS_ENGLISH {
        assert!(LANGUAGES.contains(code));
    }
    let mut names: Vec<&str> = files().map(GgufArtifact::local_name).collect();
    assert_eq!(names.len(), PACKS.len() + 2);
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), PACKS.len() + 2);
    assert_eq!(MODEL.size_label(), "1.3 GB");
}

#[test]
fn a_pack_chosen_before_is_the_one_model_now() {
    for id in LEGACY.iter().chain(&["tinyasr"]) {
        let id: TranscriptionModelId = id.parse().unwrap();
        assert_eq!(id, TranscriptionModelId::TinyAsr);
        assert_eq!(id.as_str(), "tinyasr");
    }
    assert!("tinyasr_missing".parse::<TranscriptionModelId>().is_err());
    let saved: TranscriptionSelection =
        serde_json::from_str(r#"{"model":"tinyasr_ta_te_kn_ml","language":"te"}"#).unwrap();
    assert_eq!(saved.language, "te");
    models::validate_saved(&saved).unwrap();
}

#[test]
fn it_is_offered_only_in_labs_and_starts_on_auto() {
    assert!(MODEL.id.is_labs_gated());
    assert!(!MODEL.available_where(true, true, false));
    assert!(MODEL.available_where(false, false, true));
    for language in LANGUAGES.iter().chain(&[AUTO_LANGUAGE]) {
        let selection = TranscriptionSelection {
            model: MODEL.id,
            language: language.to_string(),
        };
        models::validate_where(&selection, false, false, true).unwrap();
        assert!(models::validate_where(&selection, false, false, false).is_err());
    }
    assert!(!MODEL.supports_language("cy"));
    for language in ["en", "cy", AUTO_LANGUAGE] {
        assert_eq!(MODEL.switch_language(language), AUTO_LANGUAGE);
    }
    assert_eq!(MODEL.switch_language("te"), "te");
    // Whisper takes any language Hex names but the ones only TinyASR knows.
    let whisper = models::definition(TranscriptionModelId::WhisperLargeV3Turbo);
    for language in crate::transcription::definitions::TINYASR_ONLY {
        assert!(MODEL.supports_language(language));
        assert!(!whisper.supports_language(language));
    }
}

/// Runs `check` in its own models folder, with `install` putting files in it.
fn in_models_folder(name: &str, check: impl FnOnce(&dyn Fn(&GgufArtifact), &std::path::Path)) {
    let dir = std::env::temp_dir().join(format!("hex-tinyasr-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    models::set_test_models_dir(Some(dir.clone()));
    let install = |file: &GgufArtifact| {
        std::fs::File::create(dir.join(file.local_name()))
            .unwrap()
            .set_len(file.bytes)
            .unwrap();
    };
    check(&install, &dir);
    models::set_test_models_dir(None);
    std::fs::remove_dir_all(&dir).unwrap();
}

fn turn_on() {
    crate::labs::apply(&crate::app_settings::LabsSettings {
        tinyasr: true,
        ..Default::default()
    });
}

/// Downloads what `language` needs, and returns the bytes it reported.
fn download(language: &str) -> Result<u64> {
    use std::sync::atomic::{AtomicU8, AtomicU64};
    let downloaded = AtomicU64::new(0);
    let stage = AtomicU8::new(models::ModelPreparationStage::Downloading as u8);
    let canceled = AtomicBool::new(false);
    models::download_with_stage_progress(&MODEL, language, &canceled, &downloaded, &stage)?;
    Ok(downloaded.load(Ordering::Relaxed))
}

#[test]
fn a_language_needs_its_own_pack_and_auto_needs_all() {
    in_models_folder("ready", |install, dir| {
        let telugu = &catalog::find("te").unwrap().0.file;
        install(telugu);
        assert!(!models::is_installed(&MODEL, "te"));
        install(&VAD);
        assert!(models::is_installed(&MODEL, "te"));
        assert!(models::is_installed(&MODEL, "ta"));
        assert!(!models::is_installed(&MODEL, "hi"));
        assert!(!models::is_installed(&MODEL, AUTO_LANGUAGE));

        // Nothing is ready until its files are checked against their pins.
        assert!(!models::is_ready(&MODEL, "te"));
        assert!(models::verify_installed(&MODEL, &AtomicBool::new(false)).is_err());
        for file in [telugu, &VAD] {
            models::write_artifact_receipt(&dir.join(file.local_name()), file).unwrap();
        }
        assert!(models::is_ready(&MODEL, "te"));
        models::verify_installed(&MODEL, &AtomicBool::new(false)).unwrap();
        // Switching to a language that is here downloads nothing more.
        turn_on();
        download("te").unwrap();
        assert!(!models::is_installed(&MODEL, "hi"));

        files().for_each(install);
        assert!(models::is_installed(&MODEL, AUTO_LANGUAGE));
        models::remove_installed(&MODEL).unwrap();
        assert!(files().all(|file| !dir.join(file.local_name()).exists()));
    });
}

fn speak(languages: &[&str]) {
    crate::transcription::spoken_languages::apply(&crate::app_settings::AppSettings {
        spoken_languages: languages.iter().map(|code| (*code).to_owned()).collect(),
        ..Default::default()
    });
}

#[test]
fn auto_needs_only_the_languages_the_person_speaks() {
    in_models_folder("spoken", |install, _| {
        let pack = |language| &catalog::find(language).unwrap().0.file;
        for file in [&VAD, &LID, pack("en"), pack("te")] {
            install(file);
        }
        assert!(!models::is_installed(&MODEL, AUTO_LANGUAGE));
        speak(&["te", "en"]);
        assert!(models::is_installed(&MODEL, AUTO_LANGUAGE));
        assert_eq!(choices(), ["te", "en"]);

        // Hindi joins once its pack is here, and the others work meanwhile.
        speak(&["te", "en", "hi"]);
        assert!(!models::is_installed(&MODEL, AUTO_LANGUAGE));
        assert_eq!(choices(), ["te", "en"]);
        install(pack("hi"));
        assert!(models::is_installed(&MODEL, AUTO_LANGUAGE));
        assert_eq!(choices(), ["te", "en", "hi"]);

        speak(&[]);
        assert_eq!(choices(), LANGUAGES);
    });
}

#[test]
fn the_download_counts_every_file_and_keeps_the_ones_here() {
    in_models_folder("download", |install, dir| {
        for file in files() {
            install(file);
            models::write_artifact_receipt(&dir.join(file.local_name()), file).unwrap();
        }
        turn_on();
        assert_eq!(
            Some(download(AUTO_LANGUAGE).unwrap()),
            MODEL.download_bytes()
        );
        assert!(models::is_ready(&MODEL, AUTO_LANGUAGE));
    });
}

#[test]
fn the_languages_heard_last_stay_familiar() {
    let mut heard = Vec::new();
    for language in ["te", "en", "hi", "te", "ta", "fr"] {
        remember(&mut heard, language);
    }
    assert_eq!(heard, ["hi", "te", "ta", "fr"]);
}

#[test]
fn words_keep_script_punctuation_and_clip_times_across_pieces() {
    let word = |text: &str, start, end, join| Word {
        text: text.into(),
        start,
        end,
        join,
    };
    let mut out = Transcript::default();
    append(
        &mut out,
        vec![word("नमस्ते", 0.1, 0.5, false), word("।", 0.5, 0.6, true)],
    );
    append(&mut out, vec![word("Hello", 3.0, 3.5, false)]);
    assert_eq!(out.text, "नमस्ते। Hello");
    assert_eq!(out.segments.len(), 2);
    assert_eq!(out.segments[0].text, "नमस्ते।");
    assert_eq!(out.segments[1].text, "Hello");
    assert_eq!(out.segments[1].start_ms, 3000);
    assert_eq!(out.segments[1].end_ms, 3500);
    assert_eq!(out.words[0].start_ms, 100);
}

#[test]
fn a_quote_that_never_opened_is_dropped_after_a_sentence() {
    for (heard, written) in [
        (&["ముఖ్యమైన", "మార్గం.'"][..], "ముఖ్యమైన మార్గం."),
        (&["தொடரும்.'."], "தொடரும்."),
        (&["He", "said", "'go", "home.'"], "He said 'go home.'"),
        (&["the", "dogs'", "home."], "the dogs' home."),
        (&["don't", "go.'"], "don't go."),
    ] {
        let mut words: Vec<Word> = heard
            .iter()
            .map(|text| Word {
                text: text.to_string(),
                start: 0.0,
                end: 0.0,
                join: false,
            })
            .collect();
        drop_stray_quotes(&mut words);
        let mut out = Transcript::default();
        append(&mut out, words);
        assert_eq!(out.text, written);
    }
}
