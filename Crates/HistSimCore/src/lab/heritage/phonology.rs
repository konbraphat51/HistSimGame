//! Phoneme inventories, word generation, regular sound-change rules and loanword nativization.

use std::collections::BTreeSet;

use crate::rng::RngSplitMix;

/// Vowel letters used by every simplified phonology.
pub const VOWELS: [char; 5] = ['a', 'e', 'i', 'o', 'u'];

/// Returns true for vowel letters.
pub fn is_vowel(c: char) -> bool {
    VOWELS.contains(&c)
}

/// A language's base inventory and syllable shape (CV syllables, optional final consonant).
#[derive(Clone, Debug)]
pub struct Phonology {
    /// Native consonants.
    pub consonants: Vec<char>,
    /// Native vowels.
    pub vowels: Vec<char>,
    /// Probability that a word ends in a consonant.
    pub coda_rate: f64,
}

fn pick_distinct(pool: &[char], count: usize, rng: &mut RngSplitMix) -> Vec<char> {
    let mut pool = pool.to_vec();
    let mut out = Vec::new();
    for _ in 0..count.min(pool.len()) {
        out.push(pool.remove((rng.next_u64() % pool.len() as u64) as usize));
    }
    out
}

fn pick(pool: &[char], rng: &mut RngSplitMix) -> char {
    pool[(rng.next_u64() % pool.len() as u64) as usize]
}

impl Phonology {
    /// A Slavic-like inventory: plain stops, fricatives, liquids and five vowels.
    pub fn western(rng: &mut RngSplitMix) -> Self {
        let mut consonants = vec!['p', 't', 'k', 's', 'm', 'n', 'l', 'r', 'v'];
        consonants.extend(pick_distinct(&['b', 'd', 'g', 'x', 'z'], 2, rng));
        Self {
            consonants,
            vowels: VOWELS.to_vec(),
            coda_rate: 0.3,
        }
    }

    /// A Mesoamerican-like inventory: affricate c (ts), sh, no r, four vowels.
    pub fn valleyan(rng: &mut RngSplitMix) -> Self {
        let mut consonants = vec!['t', 'k', 'c', 'm', 'n', 'l', 'x'];
        consonants.extend(pick_distinct(&['p', 'š', 'w', 's'], 2, rng));
        Self {
            consonants,
            vowels: vec!['a', 'e', 'i', 'o'],
            coda_rate: 0.3,
        }
    }

    /// Adds a native consonant (used to build a contact partner that has it).
    pub fn with_consonant(mut self, c: char) -> Self {
        if !self.consonants.contains(&c) {
            self.consonants.push(c);
        }
        self
    }

    /// Generates a word of one to three syllables.
    pub fn generate_word(&self, rng: &mut RngSplitMix) -> String {
        let r = rng.next_f64();
        let syllables = if r < 0.25 {
            1
        } else if r < 0.75 {
            2
        } else {
            3
        };
        let mut word = String::new();
        for _ in 0..syllables {
            word.push(pick(&self.consonants, rng));
            word.push(pick(&self.vowels, rng));
        }
        if rng.next_f64() < self.coda_rate {
            word.push(pick(&self.consonants, rng));
        }
        word
    }
}

/// Families of regular sound change, for labels in the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleKind {
    /// Stops weaken to fricatives.
    Lenition,
    /// Consonant shifts before a front vowel.
    Palatalization,
    /// Word-final vowel is dropped.
    FinalVowelLoss,
    /// A vowel moves everywhere.
    VowelShift,
    /// Voiceless stop becomes voiced between vowels.
    Voicing,
}

/// One regular sound change `from -> to / context`; it applies to every word that meets the context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundRule {
    /// `from -> to` everywhere.
    Lenition {
        /// Source segment.
        from: char,
        /// Target segment.
        to: char,
    },
    /// `from -> to` before `i` or `e`.
    Palatalization {
        /// Source segment.
        from: char,
        /// Target segment.
        to: char,
    },
    /// Drops a final vowel after a consonant in words of three or more segments.
    FinalVowelLoss,
    /// `from -> to` everywhere.
    VowelShift {
        /// Source segment.
        from: char,
        /// Target segment.
        to: char,
    },
    /// `from -> to` between vowels.
    Voicing {
        /// Source segment.
        from: char,
        /// Target segment.
        to: char,
    },
}

impl SoundRule {
    /// The family this rule belongs to.
    pub fn kind(&self) -> RuleKind {
        match self {
            SoundRule::Lenition { .. } => RuleKind::Lenition,
            SoundRule::Palatalization { .. } => RuleKind::Palatalization,
            SoundRule::FinalVowelLoss => RuleKind::FinalVowelLoss,
            SoundRule::VowelShift { .. } => RuleKind::VowelShift,
            SoundRule::Voicing { .. } => RuleKind::Voicing,
        }
    }

    /// Phonological notation such as `k → č / _[i e]`.
    pub fn notation(&self) -> String {
        match *self {
            SoundRule::Lenition { from, to } | SoundRule::VowelShift { from, to } => {
                format!("{from} → {to}")
            }
            SoundRule::Palatalization { from, to } => format!("{from} → {to} / _[i e]"),
            SoundRule::FinalVowelLoss => "V → ∅ / C_#".to_string(),
            SoundRule::Voicing { from, to } => format!("{from} → {to} / V_V"),
        }
    }

    /// Applies the rule to one word.
    pub fn apply(&self, word: &str) -> String {
        let w: Vec<char> = word.chars().collect();
        let n = w.len();
        let mut out = String::with_capacity(word.len());
        for (i, &c) in w.iter().enumerate() {
            let prev = if i > 0 { Some(w[i - 1]) } else { None };
            let next = w.get(i + 1).copied();
            match *self {
                SoundRule::Lenition { from, to } | SoundRule::VowelShift { from, to } => {
                    out.push(if c == from { to } else { c })
                }
                SoundRule::Palatalization { from, to } => {
                    let front = next.is_some_and(|x| x == 'i' || x == 'e');
                    out.push(if c == from && front { to } else { c })
                }
                SoundRule::Voicing { from, to } => {
                    let between = prev.is_some_and(is_vowel) && next.is_some_and(is_vowel);
                    out.push(if c == from && between { to } else { c })
                }
                SoundRule::FinalVowelLoss => {
                    let drop = i + 1 == n && n >= 3 && is_vowel(c) && !is_vowel(w[i - 1]);
                    if !drop {
                        out.push(c)
                    }
                }
            }
        }
        out
    }
}

/// The catalog of attested changes with relative attestation weights.
pub fn catalog() -> Vec<(SoundRule, f64)> {
    use SoundRule::*;
    vec![
        (Lenition { from: 'p', to: 'f' }, 3.0),
        (Lenition { from: 'k', to: 'x' }, 2.0),
        (Lenition { from: 'b', to: 'v' }, 2.0),
        (
            Palatalization {
                from: 'k', to: 'č'
            },
            4.0,
        ),
        (
            Palatalization {
                from: 'g', to: 'ž'
            },
            2.0,
        ),
        (
            Palatalization {
                from: 's', to: 'š'
            },
            2.0,
        ),
        (
            Palatalization {
                from: 't', to: 'č'
            },
            1.5,
        ),
        (FinalVowelLoss, 4.0),
        (VowelShift { from: 'o', to: 'u' }, 2.0),
        (VowelShift { from: 'e', to: 'i' }, 2.0),
        (VowelShift { from: 'a', to: 'o' }, 1.5),
        (VowelShift { from: 'u', to: 'i' }, 1.0),
        (Voicing { from: 't', to: 'd' }, 2.0),
        (Voicing { from: 'k', to: 'g' }, 2.0),
        (Voicing { from: 'p', to: 'b' }, 1.5),
    ]
}

/// Draws one rule among those that would change at least one of `words`.
pub fn choose_rule<'a>(
    words: impl Iterator<Item = &'a str> + Clone,
    rng: &mut RngSplitMix,
) -> Option<SoundRule> {
    let candidates: Vec<(SoundRule, f64)> = catalog()
        .into_iter()
        .filter(|(rule, _)| words.clone().any(|w| rule.apply(w) != w))
        .collect();
    let total: f64 = candidates.iter().map(|(_, w)| w).sum();
    let mut roll = rng.next_f64() * total;
    for (rule, weight) in &candidates {
        if roll < *weight {
            return Some(*rule);
        }
        roll -= weight;
    }
    candidates.last().map(|(rule, _)| *rule)
}

/// Segments tried, in order, when the recipient lacks a donor segment.
fn substitutes(c: char) -> &'static [char] {
    match c {
        'c' => &['s', 't'],
        'č' => &['š', 's', 't'],
        'š' => &['s'],
        'ž' => &['z', 's'],
        'x' => &['k', 'h'],
        'w' => &['v', 'u'],
        'r' => &['l'],
        'l' => &['r'],
        'v' => &['b', 'w'],
        'z' => &['s'],
        'b' => &['p'],
        'd' => &['t'],
        'g' => &['k'],
        'f' => &['p'],
        'o' => &['u', 'a'],
        'u' => &['o', 'a'],
        'e' => &['i', 'a'],
        'i' => &['e', 'a'],
        _ => &['a'],
    }
}

/// Maps a donor word onto the recipient's inventory (the nearest native segment for each foreign one).
pub fn nativize(form: &str, inventory: &BTreeSet<char>) -> String {
    form.chars()
        .map(|c| {
            if inventory.contains(&c) {
                c
            } else {
                substitutes(c)
                    .iter()
                    .copied()
                    .find(|s| inventory.contains(s))
                    .unwrap_or('t')
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palatalization_only_before_front_vowels() {
        let rule = SoundRule::Palatalization {
            from: 'k', to: 'č'
        };
        assert_eq!(rule.apply("kara"), "kara");
        assert_eq!(rule.apply("kire"), "čire");
    }

    #[test]
    fn final_vowel_loss_keeps_short_words() {
        assert_eq!(SoundRule::FinalVowelLoss.apply("čara"), "čar");
        assert_eq!(SoundRule::FinalVowelLoss.apply("te"), "te");
    }

    #[test]
    fn nativize_replaces_missing_segments() {
        let inventory: BTreeSet<char> = "tkase".chars().collect();
        assert_eq!(nativize("čat", &inventory), "sat");
    }
}
