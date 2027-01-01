//! TinyASR, one model of small language packs on the transcription worker's
//! CPU. A chosen language runs its pack; Auto finds the language of each
//! phrase ([`spoken`]) and loads the packs it needs.

use std::io::Read;
use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use color_eyre::eyre::{Result, WrapErr, bail, eyre};
use flate2::read::GzDecoder;
use tinyasr::{Files, Models, SAMPLE_RATE, Transcription, Word, lid};

use super::definitions::text;
use super::models::{
    self, AUTO_LANGUAGE, GgufArtifact, ModelDefinition, ModelRuntime, TranscriptionModelId,
    TranscriptionSelection,
};
use super::transcript::{Transcript, TranscriptSegment};

mod catalog;
mod spoken;

use catalog::{LANGUAGES, LID};
pub(super) use catalog::{VAD, files, required};

/// Loaded packs kept in memory, about 60 MB each: enough for the languages
/// that read one phrase, so the next phrase doesn't load them again.
const LOADED: usize = spoken::READERS;

/// The languages heard last that count as familiar.
const REMEMBERED: usize = 4;

/// A phrase this surely in one language makes that language familiar.
const SURE: f32 = 0.9;

/// The most of a phrase that several packs read to name its language.
const SAMPLE: usize = 8 * SAMPLE_RATE as usize;

/// The languages whose packs also write English words, in English letters.
const READS_ENGLISH: &[&str] = &[
    "hi", "mr", "ur", "ta", "te", "kn", "ml", "bn", "gu", "pa", "si", "or", "as",
];

pub(super) const MODEL: ModelDefinition = ModelDefinition {
    id: TranscriptionModelId::TinyAsr,
    name: text("TinyASR"),
    realtime: "CPU",
    word_error_rate: None,
    streams: false,
    runtime: ModelRuntime::TinyAsr,
    languages: std::borrow::Cow::Borrowed(LANGUAGES),
    accepts_language_hint: true,
    supports_language_detection: true,
};

/// Whether `id` is TinyASR's, or one of the packs it was offered as before it
/// became one model. Their files are the same ones, so a saved choice of a
/// pack still runs without another download.
pub(super) fn is_id(id: &str) -> bool {
    matches!(
        id,
        "tinyasr"
            | "tinyasr_ta_te_kn_ml"
            | "tinyasr_hi_mr_ur"
            | "tinyasr_gu_bn_pa_si_or_as"
            | "tinyasr_bn"
            | "tinyasr_en_es_it_pt"
    )
}

/// The languages Auto chooses among: the ones the person speaks, or all of
/// them. While the rest downloads, the ones already here.
fn choices() -> Vec<&'static str> {
    let chosen = super::spoken_languages::among(LANGUAGES);
    if chosen.len() == LANGUAGES.len() {
        return chosen;
    }
    let here = |language: &&&str| {
        let pack = catalog::find(language).map(|(pack, _)| pack.file.local_name());
        pack.is_some_and(|name| models::models_dir().is_ok_and(|dir| dir.join(name).exists()))
    };
    let here: Vec<_> = chosen.iter().filter(here).copied().collect();
    if here.is_empty() { chosen } else { here }
}

/// The languages the person chose for dictation, and the ones Auto heard
/// surely since launch, the latest last.
static CHOSEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
static HEARD: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Tells Auto which languages the person's saved choices are in.
pub(crate) fn set_chosen(selections: &[TranscriptionSelection]) {
    *lock(&CHOSEN) = selections
        .iter()
        .map(|selection| selection.language.clone())
        .collect();
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}

/// Moves `language` to the end of the languages heard last.
fn remember(heard: &mut Vec<&'static str>, language: &'static str) {
    heard.retain(|known| *known != language);
    heard.push(language);
    if heard.len() > REMEMBERED {
        heard.remove(0);
    }
}

/// Which of `languages` the person uses: the system's, English, the ones they
/// chose, and the ones heard last.
fn familiar(languages: &[&str]) -> Vec<bool> {
    let system = crate::desktop::i18n::preferred_language();
    let chosen = lock(&CHOSEN);
    let heard = lock(&HEARD);
    languages
        .iter()
        .map(|language| {
            *language == "en"
                || *language == system
                || chosen.iter().any(|known| known == language)
                || heard.contains(language)
        })
        .collect()
}

/// Reads an installed file, checked against its pin unless its receipt says
/// it was checked and hasn't changed.
fn read(artifact: &GgufArtifact) -> Result<Vec<u8>> {
    let path = models::models_dir()?.join(artifact.local_name());
    let file = std::fs::File::open(&path)
        .wrap_err("A TinyASR file is missing. Download TinyASR again in Settings.")?;
    let mut compressed = Vec::new();
    file.take(artifact.bytes + 1).read_to_end(&mut compressed)?;
    if !models::artifact_receipt_matches(&path, artifact) {
        use sha2::{Digest, Sha256};
        let digest: String = Sha256::digest(&compressed)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if digest != artifact.sha256 {
            bail!(
                "{} changed. Download TinyASR again in Settings.",
                artifact.local_name()
            );
        }
    }
    let mut bytes = Vec::new();
    GzDecoder::new(&compressed[..]).read_to_end(&mut bytes)?;
    Ok(bytes)
}

type Cancel = Option<transcribe_cpp::CancelToken>;

fn check_cancel(cancel: &Cancel) -> Result<()> {
    if cancel.as_ref().is_some_and(|token| token.is_cancelled()) {
        bail!("TinyASR transcription canceled");
    }
    Ok(())
}

pub struct TinyAsr {
    vad: Vec<u8>,
    /// TinyLID, for Auto.
    identifier: Option<lid::Model>,
    /// The packs used last, by file name, the latest last.
    packs: Mutex<Vec<(&'static str, Arc<Models>)>>,
    threads: usize,
    pub selection: TranscriptionSelection,
}

impl TinyAsr {
    /// Loads what `selection` starts on: its pack, or on Auto the language
    /// identifier and the pack of the language used last.
    pub fn load(selection: &TranscriptionSelection, canceled: &AtomicBool) -> Result<Box<Self>> {
        let definition = models::validate(selection)?;
        if !matches!(definition.runtime, ModelRuntime::TinyAsr) {
            bail!("{} is not TinyASR", definition.name);
        }
        let check = || {
            if canceled.load(Ordering::Relaxed) {
                bail!("TinyASR load canceled");
            }
            Ok(())
        };
        check()?;
        let vad = read(&VAD)?;
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
        let identifier = if selection.language == AUTO_LANGUAGE {
            let mut lid =
                lid::Model::from_bytes(&read(&LID)?).map_err(|e| eyre!("TinyLID: {e}"))?;
            lid.set_vad(&vad).map_err(|e| eyre!("TinyLID: {e}"))?;
            lid.set_threads(threads);
            Some(lid)
        } else {
            None
        };
        let model = Self {
            vad,
            identifier,
            packs: Mutex::default(),
            threads,
            selection: selection.clone(),
        };
        check()?;
        let choices = choices();
        let last = lock(&HEARD).last().copied();
        let first = if selection.language != AUTO_LANGUAGE {
            vec![&selection.language[..]]
        } else if choices.len() <= LOADED {
            choices
        } else {
            let system = known(&crate::desktop::i18n::preferred_language());
            vec![last.or(system).unwrap_or("en")]
        };
        for language in first {
            check()?;
            model.pack(language)?;
        }
        Ok(Box::new(model))
    }

    /// The loaded pack for `language` and the pack's own code for it.
    fn pack(&self, language: &str) -> Result<(Arc<Models>, &'static str)> {
        let (pack, native) =
            catalog::find(language).ok_or_else(|| eyre!("TinyASR doesn't support {language}"))?;
        let name = pack.file.local_name();
        let mut packs = lock(&self.packs);
        let models = match packs.iter().position(|(loaded, _)| *loaded == name) {
            Some(index) => packs.remove(index).1,
            None => {
                let mut models = Models::load(Files {
                    asr: &read(&pack.file)?,
                    vad: &self.vad,
                })
                .map_err(|e| eyre!("TinyASR: {e}"))?;
                models.set_threads(self.threads);
                Arc::new(models)
            }
        };
        if packs.len() >= LOADED {
            packs.remove(0);
        }
        packs.push((name, models.clone()));
        Ok((models, native))
    }

    pub fn transcribe(&self, samples: &[f32]) -> Result<Transcript> {
        if !crate::labs::tinyasr() {
            bail!("TinyASR is disabled in Labs");
        }
        let cancel = super::gguf_session::job_cancel();
        let mut pieces = match &self.identifier {
            Some(identifier) => self.transcribe_auto(identifier, samples, &cancel)?,
            None => self.decode(samples, 0..samples.len(), &self.selection.language, &cancel)?,
        };
        pieces.sort_by(|a, b| a[0].start.total_cmp(&b[0].start));
        let mut out = Transcript::default();
        for words in pieces {
            append(&mut out, words);
        }
        Ok(out)
    }

    /// Each stretch in its language, then what those left unwritten in the
    /// language it is heard in by itself.
    fn transcribe_auto(
        &self,
        identifier: &lid::Model,
        samples: &[f32],
        cancel: &Cancel,
    ) -> Result<Vec<Vec<Word>>> {
        let languages = choices();
        if let [only] = languages[..] {
            return self.decode(samples, 0..samples.len(), only, cancel);
        }
        let familiar = familiar(&languages);
        let hear = |at| self.hear(identifier, samples, at, &languages, &familiar, cancel);
        let mut phrases = Vec::new();
        for (start, end) in identifier.speech_ranges(samples).unwrap_or_default() {
            phrases.push(hear(start..end)?);
        }
        let mut pieces = Vec::new();
        for stretch in spoken::stretches(&phrases, &familiar, samples.len()) {
            let language = languages[stretch.language];
            let written = self.decode(samples, stretch.at.clone(), language, cancel)?;
            let words: Vec<_> = written.iter().flatten().map(place).collect();
            pieces.extend(written);
            let inside = phrases
                .iter()
                .map(|phrase| phrase.at.clone())
                .filter(|at| at.start < stretch.at.end && at.end > stretch.at.start);
            for part in spoken::unwritten(inside, &words) {
                let phrase = hear(part)?;
                let Some(other) = phrase.other_than(stretch.language, &familiar) else {
                    continue;
                };
                pieces.extend(self.decode(samples, phrase.at, languages[other], cancel)?);
            }
        }
        Ok(pieces)
    }

    /// Which of `languages` `samples[at]` are in, by ear and, when that
    /// isn't sure, by which pack reads them best. Remembers a sure answer.
    fn hear(
        &self,
        identifier: &lid::Model,
        samples: &[f32],
        at: Range<usize>,
        languages: &[&'static str],
        familiar: &[bool],
        cancel: &Cancel,
    ) -> Result<spoken::Phrase> {
        check_cancel(cancel)?;
        let speech = &samples[at.clone()];
        let scores = identifier.predict_parallel(speech, lid::Mode::Fast);
        let score = |language: &str| {
            let heard = identifier.languages().iter();
            heard
                .zip(&scores)
                .find_map(|(code, score)| (code == lid_code(language)).then_some(*score))
        };
        let mut probabilities: Vec<f32> = languages
            .iter()
            .map(|language| score(language).unwrap_or(0.0))
            .collect();
        if languages.len() < LANGUAGES.len() {
            // It can only be one of these, however little TinyLID gives them.
            let total: f32 = probabilities.iter().sum();
            probabilities.iter_mut().for_each(|p| *p /= total.max(1e-9));
        }
        let read_by: Vec<bool> = (languages.iter())
            .map(|code| READS_ENGLISH.contains(code))
            .collect();
        let english = spoken::English {
            at: languages.iter().position(|language| *language == "en"),
            read_by: &read_by,
        };
        spoken::settle(&mut probabilities, familiar, english, |language| {
            check_cancel(cancel)?;
            let (models, native) = self.pack(languages[language])?;
            let read = models
                .read(&speech[..speech.len().min(SAMPLE)], native)
                .map_err(|e| eyre!("TinyASR: {e}"))?;
            let native = |c: char| c.is_alphabetic() && !c.is_ascii();
            Ok::<_, color_eyre::Report>((!read.words.is_empty()).then(|| spoken::Reading {
                confidence: read.confidence,
                native: read.words.iter().any(|word| word.contains(native)),
            }))
        })?;
        let sure = probabilities.iter().position(|score| *score >= SURE);
        if let Some(sure) = sure
            && at.len() >= 2 * SAMPLE_RATE as usize
        {
            remember(&mut lock(&HEARD), languages[sure]);
        }
        Ok(spoken::Phrase { at, probabilities })
    }

    /// What `samples[at]` say in `language`, in pieces of at least one word
    /// timed in the whole recording.
    fn decode(
        &self,
        samples: &[f32],
        at: Range<usize>,
        language: &str,
        cancel: &Cancel,
    ) -> Result<Vec<Vec<Word>>> {
        let mut pieces = Vec::new();
        if at.is_empty() {
            return Ok(pieces);
        }
        check_cancel(cancel)?;
        let (models, native) = self.pack(language)?;
        let offset = at.start as f32 / SAMPLE_RATE as f32;
        let mut keep = |mut words: Vec<Word>| {
            drop_stray_quotes(&mut words);
            words.retain(|word| !word.text.is_empty());
            for word in &mut words {
                word.start += offset;
                word.end += offset;
            }
            if !words.is_empty() {
                pieces.push(words);
            }
        };
        let mut decoder = Transcription::new(&models, native, tinyasr::DEFAULT_BEAM)
            .map_err(|e| eyre!("TinyASR: {e}"))?;
        for chunk in samples[at].chunks(SAMPLE_RATE as usize) {
            check_cancel(cancel)?;
            decoder.push(chunk);
            decoder.by_ref().for_each(&mut keep);
        }
        decoder.finish();
        decoder.for_each(&mut keep);
        Ok(pieces)
    }
}

/// Where a word is, in samples.
fn place(word: &Word) -> Range<usize> {
    let sample = |seconds: f32| (seconds.max(0.0) * SAMPLE_RATE as f32) as usize;
    sample(word.start)..sample(word.end)
}

/// `language` as TinyASR's own `'static` code.
fn known(language: &str) -> Option<&'static str> {
    LANGUAGES.iter().copied().find(|code| *code == language)
}

/// TinyLID's code for one of [`LANGUAGES`].
fn lid_code(language: &str) -> &str {
    match language {
        "ku" => "ku-Kurmanji",
        "ckb" => "ku-Sorani",
        language => language,
    }
}

/// Drops the closing quote the South Indian pack puts after the end of almost
/// every sentence (`మార్గం.'`), unless a quote opened before it.
fn drop_stray_quotes(words: &mut [Word]) {
    let mut open = false;
    for word in words {
        open |= word.text.starts_with('\'');
        if let Some(end) = word.text.find(".'")
            && !open
            && matches!(&word.text[end..], ".'" | ".'.")
        {
            word.text.truncate(end + 1);
        }
        open &= !word.text.ends_with('\'');
    }
}

/// Adds a piece of at least one word.
fn append(out: &mut Transcript, words: Vec<Word>) {
    let first = out.words.len();
    let start = out.text.len();
    for word in words {
        if !word.join && !out.text.is_empty() {
            out.text.push(' ');
        }
        out.text.push_str(&word.text);
        out.words.push(TranscriptSegment {
            start_ms: (word.start * 1000.).round() as i64,
            end_ms: (word.end * 1000.).round() as i64,
            text: word.text,
        });
    }
    if let (Some(from), Some(to)) = (out.words.get(first), out.words.last()) {
        out.segments.push(TranscriptSegment {
            start_ms: from.start_ms,
            end_ms: to.end_ms,
            text: out.text[start..].trim_start().to_owned(),
        });
    }
}

#[cfg(test)]
mod tests;
