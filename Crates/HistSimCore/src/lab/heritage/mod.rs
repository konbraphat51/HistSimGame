//! Language and Heritage lab model: lexicons evolving by regular sound change, splits, gap filling,
//! practice (cuisine) copy-mutation and transplants. See `Docs/Labs/Heritage.md`.

pub mod cuisine;
pub mod gap;
pub mod lexicon;
pub mod phonology;
pub mod tea;

use std::collections::{BTreeMap, BTreeSet};

use crate::rng::RngSplitMix;
use cuisine::{Ancestry, Dish, Technique};
use gap::GapDecision;
use lexicon::{CONCEPTS, Origin, Word};
use phonology::{Phonology, SoundRule, choose_rule};

/// Number of regions on the contact graph.
pub const REGION_COUNT: usize = 5;
/// Region where maize grows (index of "Maize Valley").
pub const VALLEY_REGION: usize = 4;
/// Index of the seeded Slavic-like language.
pub const WEST_LANGUAGE: usize = 0;
/// Index of the seeded indigenous language of the maize region (donor of crop words).
pub const VALLEY_LANGUAGE: usize = 1;
/// Upper bound on languages, to keep the UI readable.
pub const MAX_LANGUAGES: usize = 8;
/// Mean sound-change events per language per generation.
const CHANGE_RATE: f64 = 0.05;

const DISTANCE: [[u8; REGION_COUNT]; REGION_COUNT] = [
    [0, 1, 2, 2, 5],
    [1, 0, 2, 3, 4],
    [2, 2, 0, 1, 3],
    [2, 3, 1, 0, 2],
    [5, 4, 3, 2, 0],
];

/// Distance between two regions on the contact graph.
pub fn region_distance(a: usize, b: usize) -> u8 {
    DISTANCE[a][b]
}

/// Contact intensity between a region and the maize region, in (0, 1].
pub fn region_contact(region: usize) -> f64 {
    1.0 / (1.0 + 0.5 * region_distance(region, VALLEY_REGION) as f64)
}

/// How a transplanted language relates to the incumbents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransplantMode {
    /// Newcomers replace the incumbents: they keep their language and borrow little.
    Replacement,
    /// Newcomers arrive beside the incumbents as a minority and borrow heavily.
    Arrival,
}

impl TransplantMode {
    /// The other mode.
    pub fn toggled(self) -> Self {
        match self {
            TransplantMode::Replacement => TransplantMode::Arrival,
            TransplantMode::Arrival => TransplantMode::Replacement,
        }
    }

    /// Contact intensity, prestige of the donor and purism of the newcomers.
    fn profile(self) -> (f64, f64, f64) {
        match self {
            TransplantMode::Replacement => (0.15, 0.2, 0.55),
            TransplantMode::Arrival => (0.8, 0.7, 0.2),
        }
    }
}

/// One speech community with its lexicon and practices.
#[derive(Clone, Debug)]
pub struct Language {
    /// Display name.
    pub name: String,
    /// Index of the parent language, if any.
    pub parent: Option<usize>,
    /// Generation of birth.
    pub born_generation: u32,
    /// Region on the contact graph.
    pub region: usize,
    /// False once replaced (the lexicon stays frozen as a substrate).
    pub alive: bool,
    /// Concept (or `dish:N`) to word.
    pub lexicon: BTreeMap<String, Word>,
    /// Base inventory.
    pub phonology: Phonology,
    /// Lineage-specific multiplier of the sound-change rate.
    pub rate: f64,
    /// Contact intensity with the donor of new crops.
    pub contact: f64,
    /// Prestige of the donor in this community's eyes.
    pub prestige: f64,
    /// Preference for native material over loans.
    pub purism: f64,
    /// Dish practices, oldest first.
    pub dishes: Vec<Dish>,
    /// Whether the nixtamalization (lime) practice is adopted.
    pub lime: bool,
    /// Share of calories from maize in [0, 1].
    pub maize_dependence: f64,
    /// Whether a pellagra outbreak has been reported.
    pub pellagra_warned: bool,
    /// Set when this language arrived by transplant.
    pub transplant: Option<TransplantMode>,
    /// Number of sound changes applied.
    pub changes: u32,
}

impl Language {
    /// Segments the speakers can pronounce: base inventory plus everything in use.
    pub fn inventory(&self) -> BTreeSet<char> {
        let mut set: BTreeSet<char> = self
            .phonology
            .consonants
            .iter()
            .chain(&self.phonology.vowels)
            .copied()
            .collect();
        set.extend(self.lexicon.values().flat_map(|w| w.form.chars()));
        set
    }

    /// Applies a regular sound change to every word; returns (key, before, after) of changed words.
    pub fn apply_rule(
        &mut self,
        rule: SoundRule,
        generation: u32,
    ) -> Vec<(String, String, String)> {
        let mut changed = Vec::new();
        for (key, word) in self.lexicon.iter_mut() {
            let before = word.form.clone();
            if word.apply_rule(rule, generation) {
                changed.push((key.clone(), before, word.form.clone()));
            }
        }
        self.changes += 1;
        changed
    }

    /// Whether a maize dish exists.
    pub fn has_maize_dish(&self) -> bool {
        self.dishes.iter().any(|d| d.staple == "maize")
    }

    /// Pellagra risk: maize dependence, mostly removed by alkali (lime) treatment.
    pub fn pellagra_risk(&self) -> f64 {
        if !self.has_maize_dish() {
            return 0.0;
        }
        self.maize_dependence * if self.lime { 0.05 } else { 0.9 }
    }

    fn seeded(
        name: &str,
        region: usize,
        phonology: Phonology,
        is_valley: bool,
        rng: &mut RngSplitMix,
    ) -> Self {
        let mut lexicon: BTreeMap<String, Word> = BTreeMap::new();
        let mut used = BTreeSet::new();
        let mut fresh = |rng: &mut RngSplitMix| loop {
            let form = phonology.generate_word(rng);
            if used.insert(form.clone()) {
                return Word::new(form, 0, Origin::Proto);
            }
        };
        for info in CONCEPTS {
            if !info.is_new || (is_valley && info.id != "tea") {
                lexicon.insert(info.id.to_string(), fresh(rng));
            }
        }
        lexicon.insert("dish:0".to_string(), fresh(rng));
        let dish = if is_valley {
            Dish::native(Technique::Griddle, "maize", &["bean"], true)
        } else {
            Dish::native(Technique::Wrap, "grain", &["meat"], false)
        };
        Self {
            name: name.to_string(),
            parent: None,
            born_generation: 0,
            region,
            alive: true,
            lexicon,
            phonology,
            rate: 0.7 + 0.8 * rng.next_f64(),
            contact: region_contact(region),
            prestige: 0.5,
            purism: if is_valley { 0.4 } else { 0.5 },
            dishes: vec![dish],
            lime: is_valley,
            maize_dependence: if is_valley { 0.6 } else { 0.0 },
            pellagra_warned: false,
            transplant: None,
            changes: 0,
        }
    }
}

/// What happened, for the event log; the UI renders it in either language.
#[derive(Clone, Debug)]
pub enum LogKind {
    /// A regular sound change hit `affected` words (first few shown).
    SoundChange {
        /// The rule.
        rule: SoundRule,
        /// Changed words as (concept key, before, after).
        affected: Vec<(String, String, String)>,
    },
    /// The language forked; `child` is the daughter.
    Split {
        /// Index of the daughter.
        child: usize,
    },
    /// A language was transplanted into the maize region.
    Transplant {
        /// Index of the new language.
        child: usize,
        /// Mode used.
        mode: TransplantMode,
        /// Languages replaced.
        replaced: Vec<usize>,
    },
    /// A lexical gap was filled.
    Gap {
        /// The concept.
        concept: &'static str,
        /// Route choice with reasons.
        decision: GapDecision,
        /// Resulting form.
        form: String,
    },
    /// A dish was created by copy-mutation.
    Dish {
        /// Index into the language's dishes.
        dish: usize,
    },
    /// A filling was added to the newest maize dish.
    FillingAdded {
        /// Filling concept.
        filling: &'static str,
    },
    /// Nixtamalization adopted (auto = crisis-driven search found it).
    LimeAdopted {
        /// True when adopted by the crisis-driven search rather than by the player.
        auto: bool,
    },
    /// Nixtamalization given up.
    LimeDropped,
    /// Pellagra outbreak.
    Pellagra {
        /// Risk at the time.
        risk: f64,
    },
}

/// One log entry.
#[derive(Clone, Debug)]
pub struct LogEntry {
    /// Generation.
    pub generation: u32,
    /// Language concerned.
    pub language: usize,
    /// Event.
    pub kind: LogKind,
}

/// The whole lab world: languages, log and RNG.
pub struct World {
    /// Current generation.
    pub generation: u32,
    /// All languages ever created (dead ones included), parents before children.
    pub languages: Vec<Language>,
    /// Chronological event log.
    pub log: Vec<LogEntry>,
    /// Mode used by the next transplant.
    pub mode: TransplantMode,
    pub(crate) rng: RngSplitMix,
}

impl World {
    /// Creates the two seeded languages: Slavic-like "Westic" (Steppe) and indigenous "Valleyan" (Maize Valley).
    pub fn new(seed: u64) -> Self {
        let mut rng = RngSplitMix::new(seed);
        let west_phonology = Phonology::western(&mut rng);
        let west = Language::seeded("Westic", 0, west_phonology, false, &mut rng);
        let valley_phonology = Phonology::valleyan(&mut rng);
        let valley = Language::seeded("Valleyan", VALLEY_REGION, valley_phonology, true, &mut rng);
        Self {
            generation: 0,
            languages: vec![west, valley],
            log: Vec::new(),
            mode: TransplantMode::Replacement,
            rng,
        }
    }

    /// Root ancestor of a language.
    pub fn family_root(&self, mut idx: usize) -> usize {
        while let Some(parent) = self.languages[idx].parent {
            idx = parent;
        }
        idx
    }

    /// Languages in tree order (depth-first from the roots) with their depth.
    pub fn tree_order(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for root in 0..self.languages.len() {
            if self.languages[root].parent.is_none() {
                self.push_subtree(root, 0, &mut out);
            }
        }
        out
    }

    fn push_subtree(&self, idx: usize, depth: usize, out: &mut Vec<(usize, usize)>) {
        out.push((idx, depth));
        for (child, lang) in self.languages.iter().enumerate() {
            if lang.parent == Some(idx) {
                self.push_subtree(child, depth + 1, out);
            }
        }
    }

    pub(crate) fn push_log(&mut self, language: usize, kind: LogKind) {
        self.log.push(LogEntry {
            generation: self.generation,
            language,
            kind,
        });
    }

    fn fork(&mut self, idx: usize, region: usize) -> Language {
        let family = self.family_root(idx);
        let count = self
            .languages
            .iter()
            .enumerate()
            .filter(|(i, _)| self.family_root(*i) == family)
            .count();
        let mut child = self.languages[idx].clone();
        child.name = format!("{} {}", self.languages[family].name, count + 1);
        child.parent = Some(idx);
        child.born_generation = self.generation;
        child.region = region;
        child.alive = true;
        child.changes = 0;
        child.transplant = None;
        child.rate = (self.languages[idx].rate * (0.7 + 0.6 * self.rng.next_f64())).clamp(0.4, 2.0);
        child
    }

    /// Splits a language: the daughter settles the nearest free region (or stays as a dialect).
    pub fn split_language(&mut self, idx: usize) -> Option<usize> {
        let parent = self.languages.get(idx)?;
        if !parent.alive || self.languages.len() >= MAX_LANGUAGES {
            return None;
        }
        let from = parent.region;
        let region = (0..REGION_COUNT)
            .filter(|&r| r != VALLEY_REGION)
            .filter(|&r| !self.languages.iter().any(|l| l.alive && l.region == r))
            .min_by_key(|&r| region_distance(from, r))
            .unwrap_or(from);
        let mut child = self.fork(idx, region);
        child.contact = region_contact(region);
        self.languages.push(child);
        let child = self.languages.len() - 1;
        self.push_log(idx, LogKind::Split { child });
        Some(child)
    }

    /// Transplants a language into the maize region using the current mode; returns the new language.
    pub fn transplant(&mut self, idx: usize) -> Option<usize> {
        let source = self.languages.get(idx)?;
        if !source.alive || source.region == VALLEY_REGION || self.languages.len() >= MAX_LANGUAGES
        {
            return None;
        }
        let mode = self.mode;
        let mut replaced = Vec::new();
        if mode == TransplantMode::Replacement {
            for (i, lang) in self.languages.iter_mut().enumerate() {
                if lang.alive && lang.region == VALLEY_REGION {
                    lang.alive = false;
                    replaced.push(i);
                }
            }
        }
        let mut child = self.fork(idx, VALLEY_REGION);
        (child.contact, child.prestige, child.purism) = mode.profile();
        child.transplant = Some(mode);
        self.languages.push(child);
        let child = self.languages.len() - 1;
        self.push_log(
            idx,
            LogKind::Transplant {
                child,
                mode,
                replaced,
            },
        );
        self.fill_gap(child, "maize");
        self.adapt_dish(child);
        Some(child)
    }

    /// Introduces the next unknown crop to a language; returns its concept.
    pub fn introduce_crop(&mut self, idx: usize) -> Option<&'static str> {
        let lang = self.languages.get(idx)?;
        if !lang.alive {
            return None;
        }
        let concept = ["maize", "chili", "cacao", "bean"]
            .into_iter()
            .find(|c| !lang.lexicon.contains_key(*c))?;
        self.fill_gap(idx, concept);
        match concept {
            "maize" => self.adapt_dish(idx),
            "chili" | "bean" => self.add_filling(idx, concept),
            _ => {}
        }
        Some(concept)
    }

    /// Toggles the nixtamalization practice; adopting it also fills the lexical gap for "lime".
    pub fn toggle_lime(&mut self, idx: usize) -> bool {
        self.set_lime(idx, !self.languages[idx].lime, false)
    }

    fn set_lime(&mut self, idx: usize, adopt: bool, auto: bool) -> bool {
        if !self.languages[idx].alive || self.languages[idx].lime == adopt {
            return false;
        }
        self.languages[idx].lime = adopt;
        let generation = self.generation;
        if adopt {
            self.fill_gap(idx, "lime");
        }
        for dish in self.languages[idx]
            .dishes
            .iter_mut()
            .filter(|d| d.staple == "maize")
        {
            dish.treated = adopt;
            if adopt {
                dish.ancestry.push((Ancestry::LimeTreated, generation));
            }
        }
        let kind = if adopt {
            LogKind::LimeAdopted { auto }
        } else {
            LogKind::LimeDropped
        };
        self.push_log(idx, kind);
        true
    }

    /// Advances the world by one generation.
    pub fn advance_generation(&mut self) {
        self.generation += 1;
        for idx in 0..self.languages.len() {
            if self.languages[idx].alive {
                self.draw_sound_changes(idx);
                self.update_health(idx);
            }
        }
    }

    /// Advances the world by `n` generations.
    pub fn advance(&mut self, n: u32) {
        for _ in 0..n {
            self.advance_generation();
        }
    }

    fn draw_sound_changes(&mut self, idx: usize) {
        let lambda = CHANGE_RATE * self.languages[idx].rate;
        let threshold = (-lambda).exp();
        let mut events = 0;
        let mut p = self.rng.next_f64();
        while p > threshold && events < 3 {
            events += 1;
            p *= self.rng.next_f64();
        }
        for _ in 0..events {
            let lang = &self.languages[idx];
            let words = lang.lexicon.values().map(|w| w.form.as_str());
            let Some(rule) = choose_rule(words, &mut self.rng) else {
                return;
            };
            let generation = self.generation;
            let affected = self.languages[idx].apply_rule(rule, generation);
            self.push_log(idx, LogKind::SoundChange { rule, affected });
        }
    }

    fn update_health(&mut self, idx: usize) {
        let lang = &mut self.languages[idx];
        if lang.has_maize_dish() {
            lang.maize_dependence = (lang.maize_dependence + 0.04).min(0.85);
        }
        let risk = lang.pellagra_risk();
        if risk > 0.35 && !lang.pellagra_warned {
            lang.pellagra_warned = true;
            self.push_log(idx, LogKind::Pellagra { risk });
        }
        let lang = &self.languages[idx];
        let search = 0.12 * lang.contact;
        if lang.pellagra_warned && !lang.lime && self.rng.next_f64() < search {
            self.set_lime(idx, true, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word_of<'a>(world: &'a World, lang: usize, key: &str) -> &'a Word {
        &world.languages[lang].lexicon[key]
    }

    #[test]
    fn sound_change_is_regular_and_logged() {
        let mut world = World::new(3);
        let rule = SoundRule::Voicing { from: 't', to: 'd' };
        world.generation = 7;
        let affected = world.languages[0].apply_rule(rule, 7);
        for (key, _, after) in &affected {
            assert_eq!(&word_of(&world, 0, key).form, after);
            assert_eq!(word_of(&world, 0, key).steps.last().unwrap().generation, 7);
        }
        // Regularity: no word still meets the rule's context.
        assert!(
            world.languages[0]
                .lexicon
                .values()
                .all(|w| rule.apply(&w.form) == w.form)
        );
    }

    #[test]
    fn same_seed_is_deterministic() {
        let run = |seed| {
            let mut world = World::new(seed);
            world.split_language(0);
            world.advance(150);
            world
                .languages
                .iter()
                .map(|l| {
                    format!(
                        "{:?}",
                        l.lexicon.values().map(|w| &w.form).collect::<Vec<_>>()
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(run(5), run(5));
        assert_ne!(run(5), run(6));
    }

    #[test]
    fn daughters_diverge_but_share_ancestry() {
        let mut world = World::new(11);
        world.advance(20);
        let child = world.split_language(0).unwrap();
        let shared = word_of(&world, 0, "water").steps.len();
        world.advance(300);
        let differing = [
            "water", "fire", "mother", "river", "sun", "stone", "house", "field",
        ]
        .iter()
        .filter(|k| word_of(&world, 0, k).form != word_of(&world, child, k).form)
        .count();
        assert!(differing > 0, "daughters should diverge");
        let a = word_of(&world, 0, "water");
        let b = word_of(&world, child, "water");
        assert_eq!(a.born_form, b.born_form);
        for i in 0..shared {
            assert_eq!(a.steps[i].after, b.steps[i].after);
        }
        assert_eq!(world.languages[child].parent, Some(0));
    }

    #[test]
    fn split_limit_is_enforced() {
        let mut world = World::new(1);
        for _ in 0..20 {
            world.split_language(0);
        }
        assert!(world.languages.len() <= MAX_LANGUAGES);
    }

    #[test]
    fn replacement_names_the_dish_from_own_words() {
        let mut wrap = 0;
        for seed in 1..=20 {
            let mut world = World::new(seed);
            world.mode = TransplantMode::Replacement;
            let child = world.transplant(0).unwrap();
            let lang = &world.languages[child];
            assert!(!world.languages[VALLEY_LANGUAGE].alive);
            let dish = lang.dishes.last().unwrap();
            assert_eq!(dish.staple, "maize");
            let name = &lang.lexicon[&dish.key()];
            assert!(matches!(name.origin, Origin::Compound { .. }));
            let native_taco = &world.languages[VALLEY_LANGUAGE].lexicon["flatbread"];
            assert_ne!(name.form, native_taco.form);
            if dish.technique == Technique::Wrap {
                wrap += 1;
            }
        }
        assert!(
            wrap >= 14,
            "heritage technique should usually survive, got {wrap}/20"
        );
    }

    #[test]
    fn arrival_borrows_more_than_replacement() {
        let borrowed = |mode| {
            let mut count = 0;
            for seed in 1..=30 {
                let mut world = World::new(seed);
                world.mode = mode;
                let child = world.transplant(0).unwrap();
                for _ in 0..3 {
                    world.introduce_crop(child);
                }
                count += world.languages[child]
                    .lexicon
                    .values()
                    .filter(|w| matches!(w.origin, Origin::Borrowed { .. }))
                    .count();
            }
            count
        };
        assert!(borrowed(TransplantMode::Arrival) > 3 * borrowed(TransplantMode::Replacement));
    }

    #[test]
    fn pellagra_needs_lime_and_lime_removes_it() {
        let mut world = World::new(9);
        let child = world.transplant(0).unwrap();
        world.languages[child].lime = false;
        for _ in 0..15 {
            world.advance_generation();
            world.languages[child].lime = false;
        }
        assert!(world.languages[child].pellagra_risk() > 0.35);
        assert!(
            world
                .log
                .iter()
                .any(|e| matches!(e.kind, LogKind::Pellagra { .. }))
        );
        assert!(world.toggle_lime(child));
        assert!(world.languages[child].pellagra_risk() < 0.1);
        assert!(world.languages[child].lexicon.contains_key("lime"));
    }

    #[test]
    fn codex_chain_follows_sound_changes_of_dish_name() {
        let mut world = World::new(4);
        let child = world.transplant(0).unwrap();
        world.advance(200);
        let lang = &world.languages[child];
        let name = &lang.lexicon[&lang.dishes.last().unwrap().key()];
        let chain = name.chain_en();
        assert!(chain.starts_with(&name.born_form));
        assert!(
            !name.steps.is_empty(),
            "200 generations should change the name"
        );
        for step in &name.steps {
            assert!(chain.contains(&format!(
                "{} ({} g{})",
                step.after,
                Word::label_en(step.kind),
                step.generation
            )));
        }
        assert!(chain.ends_with(&name.form) || chain.contains(&name.form));
    }
}
