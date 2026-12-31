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

/// Has the likeliest languages read a phrase TinyLID isn't sure of. `read`
/// gives the mean log-probability of what a language writes for it, or None
/// when it writes nothing. If none reads it well, as for a noise or when the
/// language spoken isn't among them, the phrase keeps its probabilities.
pub(super) fn settle<E>(
    probabilities: &mut [f32],
    familiar: &[bool],
    mut read: impl FnMut(usize) -> Result<Option<f32>, E>,
) -> Result<(), E> {
    let heard = weighted(probabilities, familiar);
    let mut order: Vec<usize> = (0..heard.len()).collect();
    order.sort_by(|&a, &b| heard[b].total_cmp(&heard[a]));
    if heard[order[0]] >= SETTLED * heard.iter().sum::<f32>() {
        return Ok(());
    }
    let mut settled = vec![0.0; heard.len()];
    let mut best = f32::NEG_INFINITY;
    for &language in order.iter().take(READERS) {
        if let Some(reading) = read(language)? {
            best = best.max(reading);
            settled[language] = probabilities[language].max(FLOOR) * (READING * reading).exp();
        }
    }
    let total: f32 = settled.iter().sum();
    if best >= GUESS {
        for (probability, settled) in probabilities.iter_mut().zip(settled) {
            *probability = settled / total;
        }
    }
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
/// `reads_english` marks the languages whose packs also write English.
pub(super) fn prefer_mixed(probabilities: &mut [f32], english: usize, reads_english: &[bool]) {
    let mixed = (0..probabilities.len())
        .filter(|&language| reads_english[language])
        .max_by(|&a, &b| probabilities[a].total_cmp(&probabilities[b]));
    if let Some(mixed) = mixed
        && probabilities[mixed] >= MIXED
        && probabilities[english] > probabilities[mixed]
    {
        probabilities.swap(english, mixed);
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

    #[test]
    fn an_unsure_phrase_goes_to_the_language_that_reads_it_best() {
        let settled = |heard: [f32; 3], readings: [Option<f32>; 3]| {
            let mut heard = heard;
            let mut read = Vec::new();
            settle(&mut heard, &[false; 3], |language| {
                read.push(language);
                Ok::<_, ()>(readings[language])
            })
            .unwrap();
            (likeliest(&heard), heard, read)
        };
        // Sure enough: no pack reads it.
        let (language, heard, read) = settled([0.1, 0.85, 0.05], [Some(0.0); 3]);
        assert_eq!((language, heard, read), (1, [0.1, 0.85, 0.05], vec![]));
        let (language, heard, read) = settled([0.3, 0.5, 0.2], [Some(-0.1), Some(-0.5), None]);
        assert_eq!((language, read), (0, vec![1, 0, 2]));
        assert!(heard[0] > 0.9 && heard[2] == 0.0);
        // A noise, or a language none of them is, stays as unsure as it was.
        for readings in [[None; 3], [Some(-0.4), Some(-0.8), None]] {
            assert_eq!(settled([0.3, 0.5, 0.2], readings).1, [0.3, 0.5, 0.2]);
        }
        let failed = settle(&mut [0.4, 0.3, 0.3], &[false; 3], |_| Err("no pack"));
        assert_eq!(failed, Err("no pack"));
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
        let reads_english = [false, true, false];
        for (heard, given) in [
            ([0.6, 0.3, 0.1], [0.3, 0.6, 0.1]),
            ([0.8, 0.1, 0.1], [0.8, 0.1, 0.1]),
            ([0.2, 0.3, 0.5], [0.2, 0.3, 0.5]),
        ] {
            let mut heard: [f32; 3] = heard;
            prefer_mixed(&mut heard, 0, &reads_english);
            assert_eq!(heard, given);
        }
    }
}
