//! Which language each phrase of a recording is spoken in. TinyLID scores the
//! phrases one by one, and the packs read the ones it isn't sure of. The path
//! through them that costs least names the languages, so one odd phrase
//! doesn't change language and a real change does.

use std::ops::Range;

/// How much likelier a language the person already uses is than another one.
/// On FLEURS this finds 88% of 3 s phrases instead of 80%, and still finds 77%
/// of them in a language never used here.
const FAMILIAR: f32 = 6.0;

/// TinyLID settles a phrase by itself with this much of the probability.
const SETTLED: f32 = 0.8;

/// How many languages read a phrase TinyLID isn't sure of, the likeliest ones.
pub(super) const READERS: usize = 6;

/// What a reading's mean log-probability counts for: the language spoken reads
/// surer than its neighbors. On FLEURS this names 91% of 4 s phrases instead
/// of 82%, and 89% instead of 69% in the Indian languages.
const READING: f32 = 12.0;

/// A reading below this is a guess: the language spoken reads at -0.05 to -0.2.
const GUESS: f32 = -0.35;

/// How often an Indian pack writes its own language in English letters alone,
/// as for a phrase of loanwords. Otherwise such a phrase was English.
const UNMIXED: f32 = 0.02;

/// How often an Indian pack writes English with a word in its own letters,
/// for an Indian accent.
const ACCENTED: f32 = 0.3;

/// What a change of language inside one recording must be worth, in nats.
const CHANGE: f32 = 3.0;

/// No phrase counts for more than this against a language.
const FLOOR: f32 = 1e-3;

/// Speech that TinyLID needs before a phrase counts in full. Shorter ones say
/// less, and mostly follow their neighbors.
const FULL_PHRASE: usize = 3 * tinyasr::SAMPLE_RATE as usize;

/// An Indian language this likely wins over English: its pack writes English
/// words in English letters too, while the English pack leaves out the rest.
const MIXED: f32 = 0.25;

/// Speech this long without a word under it was in another language: a pack
/// mostly writes nothing for one it wasn't trained on.
const UNWRITTEN: usize = 3 * tinyasr::SAMPLE_RATE as usize / 2;

/// What a language must be heard with to write what another one didn't.
const LIKELY: f32 = 0.2;

/// A part of the recording in one language.
#[derive(Debug, PartialEq)]
pub(super) struct Stretch {
    pub at: Range<usize>,
    pub language: usize,
}

/// How a pack reads a phrase it wrote words for.
#[derive(Clone, Copy)]
pub(super) struct Reading {
    /// The mean log-probability of what it wrote.
    pub confidence: f32,
    /// Whether any word is in letters English doesn't have.
    pub native: bool,
}

/// Where English is among the languages, and which ones' packs write it too.
/// Those read English as surely as their own language, so for them only
/// TinyLID and the letters they write tell the two apart.
#[derive(Clone, Copy)]
pub(super) struct English<'a> {
    pub at: Option<usize>,
    pub read_by: &'a [bool],
}

/// Has the likeliest languages read a phrase TinyLID isn't sure of. `read` is
/// None when a pack writes nothing. If none reads it well, as for a noise or
/// when the language spoken isn't among them, the phrase keeps its
/// probabilities.
pub(super) fn settle<E>(
    probabilities: &mut [f32],
    familiar: &[bool],
    english: English,
    mut read: impl FnMut(usize) -> Result<Option<Reading>, E>,
) -> Result<(), E> {
    let heard = weighted(probabilities, familiar);
    let mut order: Vec<usize> = (0..heard.len()).collect();
    order.sort_by(|&a, &b| heard[b].total_cmp(&heard[a]));
    let first = order[0];
    let is_mixed = Some(first) == english.at
        && (probabilities.iter().zip(english.read_by)).any(|(p, by)| *by && *p >= MIXED);
    if heard[first] >= SETTLED * heard.iter().sum::<f32>() && !is_mixed {
        // An accent can make English sound like an Indian language.
        if let Some(at) = english.at
            && english.read_by[first]
            && let Some(reading) = read(first)?
            && !reading.native
            && reading.confidence >= GUESS
        {
            probabilities.swap(at, first);
        }
        return Ok(());
    }
    let mut readings = Vec::with_capacity(READERS);
    for &language in order.iter().take(READERS) {
        if let Some(reading) = read(language)? {
            readings.push((language, reading));
        }
    }
    let sure = |reading: &Reading| reading.confidence >= GUESS;
    if readings.iter().any(|(_, reading)| sure(reading)) {
        let mut settled = vec![0.0; heard.len()];
        let weigh = |language: usize, confidence: f32| {
            probabilities[language].max(FLOOR) * (READING * confidence).exp()
        };
        let indian = (readings.iter())
            .filter(|(language, _)| english.read_by[*language])
            .map(|(language, reading)| (weigh(*language, reading.confidence), reading))
            .max_by(|(a, _), (b, _)| a.total_cmp(b));
        for (language, reading) in &readings {
            let weight = weigh(*language, reading.confidence);
            match (english.at, indian) {
                (Some(at), Some((_, indian))) if at == *language => {
                    let accent = if indian.native { ACCENTED } else { 1.0 };
                    let confidence = reading.confidence.max(indian.confidence);
                    settled[at] += weigh(at, confidence) * accent;
                }
                (Some(at), _) if english.read_by[*language] && !reading.native => {
                    settled[at] += weight * (1.0 - UNMIXED);
                    settled[*language] = weight * UNMIXED;
                }
                _ => settled[*language] = weight,
            }
        }
        let total: f32 = settled.iter().sum();
        for (probability, settled) in probabilities.iter_mut().zip(settled) {
            *probability = settled / total;
        }
    }
    prefer_mixed(probabilities, english);
    Ok(())
}

/// `probabilities` with the languages the person uses made likelier.
fn weighted(probabilities: &[f32], familiar: &[bool]) -> Vec<f32> {
    probabilities
        .iter()
        .zip(familiar)
        .map(|(p, familiar)| if *familiar { p * FAMILIAR } else { *p })
        .collect()
}

/// Gives a phrase of English mixed into an Indian language to that language.
fn prefer_mixed(probabilities: &mut [f32], english: English) {
    let Some(at) = english.at else { return };
    let mixed = (0..probabilities.len())
        .filter(|&language| english.read_by[language])
        .max_by(|&a, &b| probabilities[a].total_cmp(&probabilities[b]));
    if let Some(mixed) = mixed
        && probabilities[mixed] >= MIXED
        && probabilities[at] > probabilities[mixed]
    {
        probabilities.swap(at, mixed);
    }
}

/// One phrase: where it is, and each language's probability.
pub(super) struct Phrase {
    pub at: Range<usize>,
    pub probabilities: Vec<f32>,
}

impl Phrase {
    /// What the phrase says for `language`, in nats; a short one says less.
    fn evidence(&self, language: usize) -> f32 {
        let weight = (self.at.len() as f32 / FULL_PHRASE as f32).min(1.0);
        weight * self.probabilities[language].max(FLOOR).ln()
    }

    /// The likeliest language but `silent`, which wrote nothing here. None
    /// when no other is likely, as for a cough or a noise.
    pub fn other_than(&self, silent: usize, familiar: &[bool]) -> Option<usize> {
        let mut scores = weighted(&self.probabilities, familiar);
        scores[silent] = 0.0;
        let other = likeliest(&scores);
        (self.probabilities[other] >= LIKELY).then_some(other)
    }
}

/// The stretches of a `samples`-long recording in one language each, in
/// order and covering all of it. Empty without a phrase. `familiar` marks the
/// languages the person uses.
pub(super) fn stretches(phrases: &[Phrase], familiar: &[bool], samples: usize) -> Vec<Stretch> {
    let prior = |language: usize| {
        if familiar[language] {
            FAMILIAR.ln()
        } else {
            0.0
        }
    };
    let mut scores: Vec<f32> = (0..familiar.len()).map(prior).collect();
    let mut came_from = Vec::with_capacity(phrases.len());
    for phrase in phrases {
        let best = likeliest(&scores);
        let mut from = Vec::with_capacity(scores.len());
        let mut next = Vec::with_capacity(scores.len());
        for (language, &stayed) in scores.iter().enumerate() {
            let changed = scores[best] - CHANGE + prior(language);
            let (score, origin) = if changed > stayed {
                (changed, best)
            } else {
                (stayed, language)
            };
            next.push(score + phrase.evidence(language));
            from.push(origin);
        }
        scores = next;
        came_from.push(from);
    }
    let mut language = likeliest(&scores);
    let mut spoken = Vec::with_capacity(phrases.len());
    for from in came_from.iter().rev() {
        spoken.push(language);
        language = from[language];
    }
    spoken.reverse();

    let mut stretches: Vec<Stretch> = Vec::new();
    let mut first = 0;
    for index in 1..=phrases.len() {
        if index < phrases.len() && spoken[index] == spoken[first] {
            continue;
        }
        let start = stretches.last().map_or(0, |last| last.at.end);
        // Cut in the middle of the pause between the two phrases.
        let end = phrases.get(index).map_or(samples, |next| {
            (phrases[index - 1].at.end + next.at.start) / 2
        });
        stretches.push(Stretch {
            at: start..end,
            language: spoken[first],
        });
        first = index;
    }
    stretches
}

/// The parts of `phrases` with no word of `written` (in order) under them.
pub(super) fn unwritten(
    phrases: impl Iterator<Item = Range<usize>>,
    written: &[Range<usize>],
) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    for phrase in phrases {
        let mut from = phrase.start;
        let inside = written
            .iter()
            .filter(|word| word.start < phrase.end && word.end > phrase.start);
        for word in inside.chain([&(phrase.end..phrase.end)]) {
            if word.start.saturating_sub(from) >= UNWRITTEN {
                parts.push(from..word.start);
            }
            from = from.max(word.end);
        }
    }
    parts
}

fn likeliest(scores: &[f32]) -> usize {
    (0..scores.len())
        .max_by(|&a, &b| scores[a].total_cmp(&scores[b]).then(b.cmp(&a)))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: usize = tinyasr::SAMPLE_RATE as usize;

    fn phrase(from: usize, to: usize, probabilities: [f32; 3]) -> Phrase {
        Phrase {
            at: from * SECOND..to * SECOND,
            probabilities: probabilities.to_vec(),
        }
    }

    /// Each stretch's language and samples.
    fn found(
        phrases: &[Phrase],
        familiar: [bool; 3],
        seconds: usize,
    ) -> Vec<(usize, Range<usize>)> {
        stretches(phrases, &familiar, seconds * SECOND)
            .into_iter()
            .map(|stretch| (stretch.language, stretch.at))
            .collect()
    }

    #[test]
    fn one_language_covers_the_whole_recording() {
        let phrases = [
            phrase(1, 5, [0.9, 0.02, 0.08]),
            phrase(6, 9, [0.8, 0.05, 0.15]),
        ];
        assert_eq!(found(&phrases, [false; 3], 10), [(0, 0..10 * SECOND)]);
        assert!(found(&[], [false; 3], 1).is_empty());
    }

    #[test]
    fn a_change_of_language_cuts_in_the_pause() {
        let phrases = [
            phrase(0, 4, [0.98, 0.01, 0.01]),
            phrase(6, 10, [0.001, 0.99, 0.009]),
            phrase(12, 15, [0.98, 0.01, 0.01]),
        ];
        assert_eq!(
            found(&phrases, [true, true, false], 15),
            [
                (0, 0..5 * SECOND),
                (1, 5 * SECOND..11 * SECOND),
                (0, 11 * SECOND..15 * SECOND)
            ]
        );
    }

    #[test]
    fn a_short_or_unsure_phrase_follows_its_neighbors() {
        for odd in [
            phrase(5, 6, [0.05, 0.9, 0.05]),
            phrase(5, 9, [0.3, 0.5, 0.2]),
        ] {
            let phrases = [
                phrase(0, 4, [0.95, 0.03, 0.02]),
                odd,
                phrase(10, 14, [0.95, 0.03, 0.02]),
            ];
            assert_eq!(found(&phrases, [false; 3], 14), [(0, 0..14 * SECOND)]);
        }
    }

    #[test]
    fn speech_without_words_is_found_between_and_after_them() {
        let phrases = [0..8 * SECOND, 10 * SECOND..14 * SECOND];
        let word = |from: usize, to: usize| from * SECOND / 2..to * SECOND / 2;
        let missing = |written: &[Range<usize>]| unwritten(phrases.iter().cloned(), written);
        assert_eq!(missing(&[]), phrases);
        // Words at 0-2, 5-7 and 10-12 s; the pause at 8-10 s isn't speech.
        assert_eq!(
            missing(&[word(0, 4), word(10, 14), word(20, 24)]),
            [2 * SECOND..5 * SECOND, 12 * SECOND..14 * SECOND]
        );
        // A second between words is only a slow speaker.
        let steady: Vec<_> = (0..14)
            .map(|second| word(2 * second, 2 * second + 1))
            .collect();
        assert!(missing(&steady).is_empty());
    }

    #[test]
    fn a_familiar_language_wins_a_close_call_but_not_a_clear_one() {
        let familiar = [false, true, false];
        assert_eq!(found(&[phrase(0, 3, [0.5, 0.3, 0.2])], familiar, 3)[0].0, 1);
        assert_eq!(
            found(&[phrase(0, 3, [0.95, 0.03, 0.02])], familiar, 3)[0].0,
            0
        );
    }

    const NO_ENGLISH: English = English {
        at: None,
        read_by: &[false; 3],
    };
    /// English, an Indian language, then another Indian language.
    const INDIAN: English = English {
        at: Some(0),
        read_by: &[false, true, true],
    };

    /// The phrase's likeliest language, its probabilities, and who read it;
    /// a reading is its confidence and whether it has native words.
    fn settled(
        english: English,
        mut heard: [f32; 3],
        readings: [Option<(f32, bool)>; 3],
    ) -> (usize, [f32; 3], Vec<usize>) {
        let mut read = Vec::new();
        settle(&mut heard, &[false; 3], english, |language| {
            read.push(language);
            Ok::<_, ()>(
                readings[language].map(|(confidence, native)| Reading { confidence, native }),
            )
        })
        .unwrap();
        (likeliest(&heard), heard, read)
    }

    #[test]
    fn an_unsure_phrase_goes_to_the_language_that_reads_it_best() {
        // Sure enough: no pack reads it.
        let sure = settled(NO_ENGLISH, [0.1, 0.85, 0.05], [Some((0.0, true)); 3]);
        assert_eq!(sure, (1, [0.1, 0.85, 0.05], vec![]));
        let (language, heard, read) = settled(
            NO_ENGLISH,
            [0.3, 0.5, 0.2],
            [Some((-0.1, true)), Some((-0.5, true)), None],
        );
        assert_eq!((language, read), (0, vec![1, 0, 2]));
        assert!(heard[0] > 0.9 && heard[2] == 0.0);
        // A noise, or a language none of them is, stays as unsure as it was.
        for readings in [[None; 3], [Some((-0.4, true)), Some((-0.8, true)), None]] {
            let (_, heard, _) = settled(NO_ENGLISH, [0.3, 0.5, 0.2], readings);
            assert_eq!(heard, [0.3, 0.5, 0.2]);
        }
        let failed = settle(&mut [0.4, 0.3, 0.3], &[false; 3], NO_ENGLISH, |_| {
            Err("no pack")
        });
        assert_eq!(failed, Err("no pack"));
    }

    #[test]
    fn english_is_told_from_an_indian_language_by_ear_and_by_its_letters() {
        let english = Some((-0.3, false));
        // The Indian pack reads English surer than the English one, and only
        // writes its own letters for its own language.
        let (heard_english, heard_indian) = ([0.55, 0.45, 0.0], [0.45, 0.55, 0.0]);
        for heard in [heard_english, heard_indian] {
            let letters = |native| settled(INDIAN, heard, [english, Some((-0.1, native)), None]).0;
            assert_eq!((letters(false), letters(true)), (0, 1));
        }
        // An accent: words in Indian letters, but it sounds like English.
        let accent = settled(
            INDIAN,
            [0.7, 0.05, 0.25],
            [english, Some((-0.1, true)), None],
        );
        assert_eq!(accent.0, 0);
        // Surely Indian by ear, and yet all in English letters.
        let (language, _, read) = settled(INDIAN, [0.02, 0.95, 0.03], [Some((-0.1, false)); 3]);
        assert_eq!((language, read), (0, vec![1]));
        // Surely English, and surely English with Indian words in it.
        let sure = settled(INDIAN, [0.9, 0.1, 0.0], [english; 3]);
        assert!(sure.2.is_empty());
        let native = [english, Some((-0.1, true)), Some((-0.9, true))];
        assert_eq!(settled(INDIAN, [0.7, 0.3, 0.0], native).0, 1);
    }

    #[test]
    fn only_a_likely_language_writes_what_another_left_out() {
        let unfamiliar = [false; 3];
        assert_eq!(
            phrase(0, 3, [0.4, 0.1, 0.3]).other_than(0, &unfamiliar),
            Some(2)
        );
        assert_eq!(
            phrase(0, 3, [0.1, 0.3, 0.2]).other_than(0, &unfamiliar),
            Some(1)
        );
        assert_eq!(
            phrase(0, 3, [0.7, 0.1, 0.1]).other_than(0, &unfamiliar),
            None
        );
    }

    #[test]
    fn english_mixed_into_an_indian_language_goes_to_that_language() {
        let english = English {
            at: Some(0),
            read_by: &[false, true, false],
        };
        for (heard, given) in [
            ([0.6, 0.3, 0.1], [0.3, 0.6, 0.1]),
            ([0.8, 0.1, 0.1], [0.8, 0.1, 0.1]),
            ([0.2, 0.3, 0.5], [0.2, 0.3, 0.5]),
        ] {
            let mut heard: [f32; 3] = heard;
            prefer_mixed(&mut heard, english);
            assert_eq!(heard, given);
        }
    }
}
