//! Dish practices: template (staple, technique, fillings) copy-mutated from local options, named from the lexicon.

use super::lexicon::Word;
use super::{LogKind, TransplantMode, World};

/// Cooking technique of a dish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Technique {
    /// Dough wrapped around a filling (dumpling, pirog).
    Wrap,
    /// Thin cake on a hot surface (flatbread, tortilla).
    Griddle,
}

impl Technique {
    /// Lexicon concept that names the technique's product.
    pub fn concept(self) -> &'static str {
        match self {
            Technique::Wrap => "dumpling",
            Technique::Griddle => "flatbread",
        }
    }
}

/// One ingredient of a dish's ancestry, for the Codex.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ancestry {
    /// Technique kept from the ancestral cuisine.
    TechniqueInherited,
    /// Technique copied from the neighbors.
    TechniqueBorrowed,
    /// Staple taken from the local environment.
    StapleLocal(&'static str),
    /// Filling added once the ingredient became known.
    FillingAdded(&'static str),
    /// Alkali (lime) treatment of maize.
    LimeTreated,
}

/// A dish practice.
#[derive(Clone, Debug)]
pub struct Dish {
    /// Staple concept.
    pub staple: &'static str,
    /// Technique.
    pub technique: Technique,
    /// Filling concepts.
    pub fillings: Vec<&'static str>,
    /// Whether the staple is alkali-treated.
    pub treated: bool,
    /// Generation of creation.
    pub born_generation: u32,
    /// Index of the dish it was copy-mutated from.
    pub parent: Option<usize>,
    /// Ancestry notes with generation.
    pub ancestry: Vec<(Ancestry, u32)>,
    /// Index of this dish in its language (name key is `dish:<index>`).
    pub index: usize,
}

impl Dish {
    /// A founding dish of a seeded language.
    pub fn native(
        technique: Technique,
        staple: &'static str,
        fillings: &[&'static str],
        treated: bool,
    ) -> Self {
        Self {
            staple,
            technique,
            fillings: fillings.to_vec(),
            treated,
            born_generation: 0,
            parent: None,
            ancestry: vec![(Ancestry::TechniqueInherited, 0)],
            index: 0,
        }
    }

    /// Lexicon key of the dish name.
    pub fn key(&self) -> String {
        format!("dish:{}", self.index)
    }
}

impl World {
    /// Copy-mutates the ancestral dish to the local staple (maize); the name is compounded from own words.
    pub(crate) fn adapt_dish(&mut self, idx: usize) {
        let lang = &self.languages[idx];
        if lang.has_maize_dish() || !lang.lexicon.contains_key("maize") {
            return;
        }
        let keep = match lang.transplant {
            Some(TransplantMode::Arrival) => 0.35,
            _ => 0.85,
        };
        let parent = &lang.dishes[0];
        let (technique, technique_note) = if self.rng.next_f64() < keep {
            (parent.technique, Ancestry::TechniqueInherited)
        } else {
            (Technique::Griddle, Ancestry::TechniqueBorrowed)
        };
        let generation = self.generation;
        let mut ancestry = vec![
            (technique_note, generation),
            (Ancestry::StapleLocal("maize"), generation),
        ];
        let mut fillings = parent.fillings.clone();
        for known in ["bean", "chili"] {
            if lang.lexicon.contains_key(known) {
                fillings.push(known);
                ancestry.push((Ancestry::FillingAdded(known), generation));
            }
        }
        if lang.lime {
            ancestry.push((Ancestry::LimeTreated, generation));
        }
        let parts = ["maize", technique.concept()]
            .map(|c| (c.to_string(), lang.lexicon[c].clone()))
            .to_vec();
        let dish = Dish {
            staple: "maize",
            technique,
            fillings,
            treated: lang.lime,
            born_generation: generation,
            parent: Some(0),
            ancestry,
            index: lang.dishes.len(),
        };
        self.install_dish(idx, dish, Word::compound(parts, generation, None));
    }

    /// Adds a filling to the newest maize dish (a practice variant; the name stays).
    pub(crate) fn add_filling(&mut self, idx: usize, filling: &'static str) {
        let generation = self.generation;
        let lang = &mut self.languages[idx];
        let Some(dish) = lang.dishes.iter_mut().rev().find(|d| d.staple == "maize") else {
            return;
        };
        if dish.fillings.contains(&filling) {
            return;
        }
        dish.fillings.push(filling);
        dish.ancestry
            .push((Ancestry::FillingAdded(filling), generation));
        self.push_log(idx, LogKind::FillingAdded { filling });
    }

    fn install_dish(&mut self, idx: usize, dish: Dish, name: Word) {
        let index = dish.index;
        let lang = &mut self.languages[idx];
        lang.lexicon.insert(dish.key(), name);
        lang.dishes.push(dish);
        self.push_log(idx, LogKind::Dish { dish: index });
    }
}
