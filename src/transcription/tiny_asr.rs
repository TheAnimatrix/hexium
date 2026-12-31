//! TinyASR runs a selected pack on the transcription worker's CPU. A pack
//! shares Silero and (for Auto) TinyLID with the other installed packs.

use std::borrow::Cow;
use std::io::Read;
use std::sync::atomic::AtomicBool;

use color_eyre::eyre::{Result, WrapErr, bail, eyre};
use flate2::read::GzDecoder;
use tinyasr::{Files, Models, Transcription, Word, lid};

use super::models::{
    self, AUTO_LANGUAGE, GgufArtifact, ModelDefinition, ModelRuntime, TranscriptionModelId,
    TranscriptionSelection,
};
use super::transcript::{Transcript, TranscriptSegment};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Pack(&'static str);

impl Pack {
    pub fn id(self) -> &'static str {
        self.0
    }

    pub fn parse(id: &str) -> Option<Self> {
        models::MODELS.iter().find_map(|model| match model.id {
            TranscriptionModelId::TinyAsr(pack) if pack.id() == id => Some(pack),
            _ => None,
        })
    }
}

const fn artifact(
    filename: &'static str,
    local: &'static str,
    bytes: u64,
    sha256: &'static str,
) -> GgufArtifact {
    GgufArtifact {
        filename: Cow::Borrowed(filename),
        stored_as: Some(local),
        repository: "TelegramMessenger/TinyASR",
        revision: "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239",
        bytes,
        sha256: Cow::Borrowed(sha256),
        architecture: "tinyasr",
        variant: Cow::Borrowed(local),
    }
}

const VAD: GgufArtifact = artifact(
    "models/silero_vad.onnx.gz",
    "tinyasr-silero.onnx.gz",
    1_936_861,
    "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
);
const LID: GgufArtifact = artifact(
    "models/tinylid.bin.gz",
    "tinyasr-tinylid.bin.gz",
    3_877_996,
    "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876",
);

pub(super) fn dependencies(model: &ModelDefinition) -> &'static [GgufArtifact] {
    static MULTILINGUAL: &[GgufArtifact] = &[VAD, LID];
    static SINGLE: &[GgufArtifact] = &[VAD];
    match model.runtime {
        ModelRuntime::TinyAsr(_) if model.supports_language_detection => MULTILINGUAL,
        ModelRuntime::TinyAsr(_) => SINGLE,
        _ => &[],
    }
}

const fn pack(
    id: &'static str,
    name: &'static str,
    languages: &'static [&'static str],
    file: GgufArtifact,
) -> ModelDefinition {
    ModelDefinition {
        id: TranscriptionModelId::TinyAsr(Pack(id)),
        name: Cow::Borrowed(name),
        realtime: "CPU",
        word_error_rate: None,
        streams: false,
        runtime: ModelRuntime::TinyAsr(file),
        languages: Cow::Borrowed(languages),
        accepts_language_hint: true,
        supports_language_detection: languages.len() > 1,
    }
}

pub(super) const SOUTH: ModelDefinition = pack(
    "tinyasr_ta_te_kn_ml",
    "TinyASR · TA / TE / KN / ML",
    &["ta", "te", "kn", "ml"],
    artifact(
        "models/ta-te-kn-ml.tzf.gz",
        "tinyasr-ta-te-kn-ml.tzf.gz",
        38_749_394,
        "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853",
    ),
);
pub(super) const HINDI: ModelDefinition = pack(
    "tinyasr_hi_mr_ur",
    "TinyASR · HI / MR / UR",
    &["hi", "mr", "ur"],
    artifact(
        "models/hi-mr-ur.tzf.gz",
        "tinyasr-hi-mr-ur.tzf.gz",
        31_845_582,
        "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed",
    ),
);
pub(super) const GUJARATI: ModelDefinition = pack(
    "tinyasr_gu_bn_pa_si_or_as",
    "TinyASR · GU / BN / PA / SI / OR / AS",
    &["gu", "bn", "pa", "si", "or", "as"],
    artifact(
        "models/gu-bn-pa-si-or-as.tzf.gz",
        "tinyasr-gu-bn-pa-si-or-as.tzf.gz",
        38_290_793,
        "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d",
    ),
);
pub(super) const BANGLA: ModelDefinition = pack(
    "tinyasr_bn",
    "TinyASR · Bangla",
    &["bn"],
    artifact(
        "models/bn.tzf.gz",
        "tinyasr-bn.tzf.gz",
        35_834_382,
        "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791",
    ),
);
pub(super) const ENGLISH: ModelDefinition = pack(
    "tinyasr_en_es_it_pt",
    "TinyASR · EN / ES / IT / PT",
    &["en", "es", "it", "pt"],
    artifact(
        "models/en-es-it-pt.tzf.gz",
        "tinyasr-en-es-it-pt.tzf.gz",
        32_201_841,
        "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
    ),
);

pub struct TinyAsr {
    models: Models,
    identifier: Option<lid::Model>,
    pub selection: TranscriptionSelection,
}

impl TinyAsr {
    pub fn load(selection: &TranscriptionSelection, canceled: &AtomicBool) -> Result<Box<Self>> {
        let definition = models::validate(selection)?;
        let ModelRuntime::TinyAsr(pack) = &definition.runtime else {
            bail!("Expected a TinyASR language pack");
        };
        let read = |artifact: &GgufArtifact| -> Result<Vec<u8>> {
            if canceled.load(std::sync::atomic::Ordering::Relaxed) {
                bail!("TinyASR load canceled");
            }
            let path = models::models_dir()?.join(artifact.local_name());
            let file = std::fs::File::open(path)
                .wrap_err("TinyASR file missing. Install the pack again.")?;
            let mut compressed = Vec::new();
            file.take(artifact.bytes + 1).read_to_end(&mut compressed)?;
            use sha2::{Digest, Sha256};
            if compressed.len() as u64 != artifact.bytes
                || Sha256::digest(&compressed)
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>()
                    != artifact.sha256
            {
                bail!("{} changed. Install the pack again.", artifact.local_name());
            }
            let mut bytes = Vec::new();
            GzDecoder::new(&compressed[..]).read_to_end(&mut bytes)?;
            Ok(bytes)
        };
        let vad = read(&VAD)?;
        let mut models = Models::load(Files {
            asr: &read(pack)?,
            vad: &vad,
        })
        .map_err(|e| eyre!("TinyASR: {e}"))?;
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
        models.set_threads(threads);
        if !definition
            .languages
            .iter()
            .all(|code| models.langs().contains(code))
        {
            bail!("TinyASR pack languages do not match the catalog");
        }
        let identifier = if selection.language == AUTO_LANGUAGE {
            let mut lid =
                lid::Model::from_bytes(&read(&LID)?).map_err(|e| eyre!("TinyLID: {e}"))?;
            lid.set_vad(&vad).map_err(|e| eyre!("TinyLID: {e}"))?;
            lid.set_threads(threads);
            Some(lid)
        } else {
            None
        };
        Ok(Box::new(Self {
            models,
            identifier,
            selection: selection.clone(),
        }))
    }

    pub fn transcribe(&self, samples: &[f32]) -> Result<Transcript> {
        if !crate::labs::tinyasr() {
            bail!("TinyASR is disabled in Labs");
        }
        let mut out = Transcript::default();
        if samples.is_empty() {
            return Ok(out);
        }
        let cancel = super::gguf_session::job_cancel();
        let check_cancel = || -> Result<()> {
            if cancel.as_ref().is_some_and(|token| token.is_cancelled()) {
                bail!("TinyASR transcription canceled");
            }
            Ok(())
        };
        let detected;
        let language = if let Some(lid) = &self.identifier {
            // A file can start with silence. Bound the detector's working
            // set while looking for the first speech in the clip.
            let mut windows = samples.chunks(30 * tinyasr::SAMPLE_RATE as usize);
            detected = loop {
                check_cancel()?;
                let Some(window) = windows.next() else {
                    return Ok(out);
                };
                if let Some((language, _)) = lid.detect(window, &self.models.langs()) {
                    break language;
                }
            };
            detected.as_str()
        } else {
            &self.selection.language
        };
        let mut decoder = Transcription::new(&self.models, language, tinyasr::DEFAULT_BEAM)
            .map_err(|e| eyre!("TinyASR: {e}"))?;
        for chunk in samples.chunks(tinyasr::SAMPLE_RATE as usize) {
            check_cancel()?;
            decoder.push(chunk);
            for words in decoder.by_ref() {
                append(&mut out, words);
            }
        }
        decoder.finish();
        for words in decoder {
            append(&mut out, words);
        }
        Ok(out)
    }
}

fn append(out: &mut Transcript, words: Vec<Word>) {
    let first = out.words.len();
    let start = out.text.len();
    for word in words {
        if word.text.is_empty() {
            continue;
        }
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
    if let Some(word) = out.words.get(first) {
        out.segments.push(TranscriptSegment {
            start_ms: word.start_ms,
            end_ms: out.words.last().unwrap().end_ms,
            text: out.text[start..].trim_start().to_owned(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_have_stable_ids_and_only_offer_their_own_languages() {
        for model in [&SOUTH, &HINDI, &GUJARATI, &BANGLA, &ENGLISH] {
            let id = model.id;
            assert_eq!(id.as_str().parse::<TranscriptionModelId>().unwrap(), id);
            assert!(model.download_bytes().unwrap() < 45_000_000);
            assert!(id.is_labs_gated());
            assert!(!model.available_where(true, true, false));
            assert!(model.available_where(false, false, true));
            assert!(!model.streams);
            assert!(!model.supports_language("zh"));
            assert_eq!(
                model.supports_language(AUTO_LANGUAGE),
                model.languages.len() > 1
            );
            for code in model.languages.iter() {
                assert!(model.language_choices().contains(code));
                assert!(models::is_known_language(code));
                assert_eq!(model.switch_language(code), *code);
                let selection = TranscriptionSelection {
                    model: id,
                    language: code.to_string(),
                };
                models::validate_saved(&selection).unwrap();
                assert!(models::validate_where(&selection, false, false, false).is_err());
                models::validate_where(&selection, false, false, true).unwrap();
            }
        }
        assert_eq!(SOUTH.switch_language("en"), AUTO_LANGUAGE);
        assert_eq!(BANGLA.switch_language("en"), "bn");
        assert!(
            !models::definition(TranscriptionModelId::WhisperLargeV3Turbo).supports_language("or")
        );
        assert!(
            models::validate_saved(&TranscriptionSelection {
                model: BANGLA.id,
                language: "hi".into(),
            })
            .is_err()
        );
        assert!("tinyasr_missing".parse::<TranscriptionModelId>().is_err());
    }

    #[test]
    fn a_pack_without_its_shared_files_is_not_ready() {
        let dir = std::env::temp_dir().join(format!("hex-tinyasr-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        models::set_test_models_dir(Some(dir.clone()));
        let install = |file: &GgufArtifact| {
            std::fs::File::create(dir.join(file.local_name()))
                .unwrap()
                .set_len(file.bytes)
                .unwrap();
        };
        install(SOUTH.runtime.artifact().unwrap());
        assert!(!models::is_installed(&SOUTH, "te"));
        install(&VAD);
        assert!(!models::is_installed(&SOUTH, AUTO_LANGUAGE));
        install(&LID);
        assert!(models::is_installed(&SOUTH, "te"));
        assert!(!models::is_ready(&SOUTH, "te"));
        assert!(models::verify_installed(&SOUTH, &AtomicBool::new(false)).is_err());
        models::remove_installed(&SOUTH).unwrap();
        assert!(dir.join(VAD.local_name()).exists());
        assert!(dir.join(LID.local_name()).exists());
        models::set_test_models_dir(None);
        std::fs::remove_dir_all(&dir).unwrap();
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
        append(&mut out, vec![]);
        append(&mut out, vec![word("भारत", 1.0, 1.5, false)]);
        assert_eq!(out.text, "नमस्ते। भारत");
        assert_eq!(out.segments.len(), 2);
        assert_eq!(out.segments[0].text, "नमस्ते।");
        assert_eq!(out.segments[1].text, "भारत");
        assert_eq!(out.segments[1].end_ms, 1500);
        assert_eq!(out.words[0].start_ms, 100);
    }
}
