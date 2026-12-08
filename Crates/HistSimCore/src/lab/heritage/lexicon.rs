//! Concept table, words with etymology (origin plus applied sound changes) and compounding.

use super::phonology::{RuleKind, SoundRule, is_vowel};

/// Metadata of one concept slot in the lexicon.
pub struct ConceptInfo {
    /// English gloss, also the lexicon key.
    pub id: &'static str,
    /// Japanese gloss for the UI.
    pub ja: &'static str,
    /// True for concepts a Slavic-like lineage has never met (gap-filling targets).
    pub is_new: bool,
    /// How readily this kind of word is borrowed (cultural and trade vocabulary: high).
    pub borrowability: f64,
    /// An existing concept this one resembles, with similarity, for semantic extension.
    pub similar: Option<(&'static str, f64)>,
    /// Native description used for coinage by compounding.
    pub coin: Option<[&'static str; 2]>,
    /// Descriptive structure of the donor word, used for calques.
    pub gloss: Option<[&'static str; 2]>,
}

const fn old(id: &'static str, ja: &'static str) -> ConceptInfo {
    ConceptInfo {
        id,
        ja,
        is_new: false,
        borrowability: 0.2,
        similar: None,
        coin: None,
        gloss: None,
    }
}

const fn novel(
    id: &'static str,
    ja: &'static str,
    borrowability: f64,
    similar: Option<(&'static str, f64)>,
    coin: [&'static str; 2],
    gloss: Option<[&'static str; 2]>,
) -> ConceptInfo {
    ConceptInfo {
        id,
        ja,
        is_new: true,
        borrowability,
        similar,
        coin: Some(coin),
        gloss,
    }
}

/// All concepts: native vocabulary first, then new concepts that open lexical gaps.
pub const CONCEPTS: &[ConceptInfo] = &[
    old("water", "水"),
    old("fire", "火"),
    old("mother", "母"),
    old("river", "川"),
    old("sun", "太陽"),
    old("stone", "石"),
    old("house", "家"),
    old("field", "畑"),
    old("salt", "塩"),
    old("tree", "木"),
    old("fish", "魚"),
    old("milk", "乳"),
    old("grain", "穀物"),
    old("bread", "パン"),
    old("flatbread", "薄焼き"),
    old("meat", "肉"),
    old("ash", "灰"),
    old("pepper", "胡椒"),
    old("dumpling", "包み餅"),
    old("grind", "挽く"),
    old("cook", "煮る"),
    old("cheese", "チーズ"),
    old("wrap", "包む"),
    novel(
        "maize",
        "トウモロコシ",
        0.8,
        Some(("grain", 0.8)),
        ["sun", "grain"],
        Some(["mother", "grain"]),
    ),
    novel(
        "chili",
        "唐辛子",
        0.8,
        Some(("pepper", 0.9)),
        ["fire", "pepper"],
        Some(["fire", "salt"]),
    ),
    novel("cacao", "カカオ", 0.95, None, ["water", "tree"], None),
    novel(
        "bean",
        "豆",
        0.6,
        Some(("grain", 0.4)),
        ["field", "grain"],
        None,
    ),
    novel(
        "lime",
        "石灰",
        0.5,
        Some(("ash", 0.7)),
        ["stone", "ash"],
        Some(["ash", "stone"]),
    ),
    novel("tea", "茶", 0.9, None, ["tree", "water"], None),
];

/// Looks up a concept by id.
pub fn concept_info(id: &str) -> Option<&'static ConceptInfo> {
    CONCEPTS.iter().find(|c| c.id == id)
}

/// How a loanword reached the recipient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// Direct neighbor contact.
    Contact,
    /// Overland trade route.
    Land,
    /// Maritime trade route.
    Sea,
}

/// Where a word came from.
#[derive(Clone, Debug)]
pub enum Origin {
    /// Inherited from the proto-language.
    Proto,
    /// Borrowed and nativized.
    Borrowed {
        /// Donor language name.
        from: String,
        /// Donor form before nativization.
        source_form: String,
        /// Route of transmission.
        channel: Channel,
    },
    /// Loan translation of the donor's descriptive structure.
    Calque {
        /// Donor form.
        source_form: String,
        /// Native words used, as (concept, word at that time).
        parts: Vec<(String, Word)>,
    },
    /// Coinage by compounding native words.
    Compound {
        /// Native words used, as (concept, word at that time).
        parts: Vec<(String, Word)>,
    },
    /// An existing word extended to a new concept.
    Extension {
        /// The concept the word originally named.
        from: String,
    },
}

/// One applied regular sound change in a word's history.
#[derive(Clone, Debug)]
pub struct Step {
    /// Generation of the change.
    pub generation: u32,
    /// Family of the change.
    pub kind: RuleKind,
    /// Notation, e.g. `k → č / _[i e]`.
    pub notation: String,
    /// Form after the change.
    pub after: String,
}

/// A word with its full etymology.
#[derive(Clone, Debug)]
pub struct Word {
    /// Current form.
    pub form: String,
    /// Form when the word entered the language.
    pub born_form: String,
    /// Generation when the word entered the language.
    pub born_generation: u32,
    /// Origin of the word.
    pub origin: Origin,
    /// Sound changes applied since birth, oldest first.
    pub steps: Vec<Step>,
}

/// Joins two forms with a linking vowel when two consonants would meet.
pub fn join_forms(a: &str, b: &str) -> String {
    let clash = a.chars().last().is_some_and(|c| !is_vowel(c))
        && b.chars().next().is_some_and(|c| !is_vowel(c));
    format!("{a}{}{b}", if clash { "o" } else { "" })
}

impl Word {
    /// Creates a word at `generation`.
    pub fn new(form: String, generation: u32, origin: Origin) -> Self {
        Self {
            born_form: form.clone(),
            form,
            born_generation: generation,
            origin,
            steps: Vec::new(),
        }
    }

    /// Creates a compound (or calque when `donor_form` is given) of native words.
    pub fn compound(
        parts: Vec<(String, Word)>,
        generation: u32,
        donor_form: Option<String>,
    ) -> Self {
        let form = parts
            .iter()
            .skip(1)
            .fold(parts[0].1.form.clone(), |acc, (_, w)| {
                join_forms(&acc, &w.form)
            });
        let origin = match donor_form {
            Some(source_form) => Origin::Calque { source_form, parts },
            None => Origin::Compound { parts },
        };
        Word::new(form, generation, origin)
    }

    /// Applies a sound change; returns true if the form changed.
    pub fn apply_rule(&mut self, rule: SoundRule, generation: u32) -> bool {
        let after = rule.apply(&self.form);
        if after == self.form {
            return false;
        }
        self.steps.push(Step {
            generation,
            kind: rule.kind(),
            notation: rule.notation(),
            after: after.clone(),
        });
        self.form = after;
        true
    }

    /// Renders `*proto > form (label gN) > ...`; `label` names a change family.
    pub fn chain(&self, label: &dyn Fn(RuleKind) -> String) -> String {
        let star = if matches!(self.origin, Origin::Proto) {
            "*"
        } else {
            ""
        };
        let mut text = format!("{star}{}", self.born_form);
        for step in &self.steps {
            text.push_str(&format!(
                " > {} ({} g{})",
                step.after,
                label(step.kind),
                step.generation
            ));
        }
        text
    }

    /// English label of a change family.
    pub fn label_en(kind: RuleKind) -> String {
        match kind {
            RuleKind::Lenition => "lenition",
            RuleKind::Palatalization => "palatalization",
            RuleKind::FinalVowelLoss => "final-vowel loss",
            RuleKind::VowelShift => "vowel shift",
            RuleKind::Voicing => "voicing",
        }
        .to_string()
    }

    /// English etymology chain.
    pub fn chain_en(&self) -> String {
        self.chain(&Word::label_en)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_lists_steps_with_generations() {
        let mut word = Word::new("kire".into(), 0, Origin::Proto);
        word.apply_rule(
            SoundRule::Palatalization {
                from: 'k', to: 'č'
            },
            12,
        );
        word.apply_rule(SoundRule::FinalVowelLoss, 30);
        assert_eq!(
            word.chain_en(),
            "*kire > čire (palatalization g12) > čir (final-vowel loss g30)"
        );
    }

    #[test]
    fn join_inserts_linking_vowel_only_for_clashes() {
        assert_eq!(join_forms("sun", "zrn"), "sunozrn");
        assert_eq!(join_forms("suna", "zrn"), "sunazrn");
    }
}
