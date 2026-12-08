//! Lexical gap filling: borrowing, calque, coinage or semantic extension, chosen by contact, prestige and purism.

use super::lexicon::{Channel, Origin, Word, concept_info};
use super::phonology::nativize;
use super::{LogKind, VALLEY_LANGUAGE, World};

/// A way to name a new concept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GapRoute {
    /// Borrow and nativize the donor's word.
    Borrow,
    /// Translate the donor's descriptive structure with native words.
    Calque,
    /// Compound native words.
    Coinage,
    /// Extend an existing word.
    Extension,
}

/// The route chosen and the pressures behind it.
#[derive(Clone, Debug)]
pub struct GapDecision {
    /// Chosen route.
    pub route: GapRoute,
    /// Relative weights of the four routes, as normalized shares.
    pub shares: [(GapRoute, f64); 4],
    /// Contact intensity with the donor.
    pub contact: f64,
    /// Donor prestige.
    pub prestige: f64,
    /// Purism of the recipient.
    pub purism: f64,
}

impl World {
    /// Gives `idx` a word for `concept` if it has none; logs the route and its reason.
    pub fn fill_gap(&mut self, idx: usize, concept: &'static str) -> Option<GapDecision> {
        let info = concept_info(concept)?;
        let lang = &self.languages[idx];
        if lang.lexicon.contains_key(concept) {
            return None;
        }
        let donor = &self.languages[VALLEY_LANGUAGE];
        let source = donor.lexicon.get(concept).cloned();
        let native = |pair: Option<[&'static str; 2]>| {
            pair.and_then(|p| {
                p.iter()
                    .map(|c| lang.lexicon.get(*c).map(|w| (c.to_string(), w.clone())))
                    .collect::<Option<Vec<_>>>()
            })
        };
        let calque_parts = source.as_ref().and_then(|_| native(info.gloss));
        let coin_parts = native(info.coin);
        let extended = info
            .similar
            .and_then(|(c, s)| lang.lexicon.get(c).map(|w| (c, w.clone(), s)));
        let (contact, prestige, purism) = (lang.contact, lang.prestige, lang.purism);

        let borrow = if source.is_some() {
            info.borrowability * contact * prestige * (1.0 - purism)
        } else {
            0.0
        };
        let calque = if calque_parts.is_some() {
            purism * contact * 0.8
        } else {
            0.0
        };
        let coinage = if coin_parts.is_some() {
            (0.3 + purism) * (1.0 - contact) * 0.9
        } else {
            0.0
        };
        let extension = extended
            .as_ref()
            .map_or(0.0, |(_, _, s)| s * 0.5 * (1.0 - contact * prestige));
        let raw = [
            (GapRoute::Borrow, borrow),
            (GapRoute::Calque, calque),
            (GapRoute::Coinage, coinage),
            (GapRoute::Extension, extension),
        ];
        let total: f64 = raw.iter().map(|(_, w)| w).sum::<f64>().max(1e-9);
        let shares = raw.map(|(r, w)| (r, w / total));
        let mut roll = self.rng.next_f64();
        let mut route = GapRoute::Coinage;
        for (r, share) in shares {
            if roll < share {
                route = r;
                break;
            }
            roll -= share;
        }

        let generation = self.generation;
        let word = match route {
            GapRoute::Borrow => {
                let src = source.expect("borrow requires a donor word");
                let form = nativize(&src.form, &lang.inventory());
                let origin = Origin::Borrowed {
                    from: donor.name.clone(),
                    source_form: src.form,
                    channel: Channel::Contact,
                };
                Word::new(form, generation, origin)
            }
            GapRoute::Calque => {
                let src = source.expect("calque requires a donor word");
                Word::compound(calque_parts.expect("checked"), generation, Some(src.form))
            }
            GapRoute::Coinage => {
                Word::compound(coin_parts.expect("coinage parts"), generation, None)
            }
            GapRoute::Extension => {
                let (from, word, _) = extended.expect("extension source");
                Word {
                    origin: Origin::Extension {
                        from: from.to_string(),
                    },
                    ..word
                }
            }
        };
        let form = word.form.clone();
        self.languages[idx]
            .lexicon
            .insert(concept.to_string(), word);
        let decision = GapDecision {
            route,
            shares,
            contact,
            prestige,
            purism,
        };
        self.push_log(
            idx,
            LogKind::Gap {
                concept,
                decision: decision.clone(),
                form,
            },
        );
        Some(decision)
    }
}
