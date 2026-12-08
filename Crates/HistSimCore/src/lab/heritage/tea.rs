//! The "tea route" demo: one concept borrowed over land and over sea yields two word shapes (cha-type vs te-type).

use super::lexicon::{Channel, Origin, Word};
use super::phonology::{Phonology, SoundRule, nativize};
use crate::rng::RngSplitMix;
use std::collections::BTreeSet;

/// Result of the demo.
#[derive(Clone, Debug)]
pub struct TeaRoute {
    /// Proto-form of the donor.
    pub proto: Word,
    /// Northern donor dialect (palatalized), which the overland trade met.
    pub north: Word,
    /// Southern donor dialect (conservative), which the sea trade met.
    pub south: Word,
    /// Word in the overland recipient.
    pub land: Word,
    /// Word in the maritime recipient.
    pub sea: Word,
}

fn recipient_inventory(phonology: &Phonology) -> BTreeSet<char> {
    phonology
        .consonants
        .iter()
        .chain(&phonology.vowels)
        .copied()
        .collect()
}

fn borrow(source: &Word, from: &str, channel: Channel, phonology: &Phonology) -> Word {
    let form = nativize(&source.form, &recipient_inventory(phonology));
    let origin = Origin::Borrowed {
        from: from.to_string(),
        source_form: source.form.clone(),
        channel,
    };
    Word::new(form, 0, origin)
}

/// Runs the tea route: the donor splits into two dialects with different sound changes, and two
/// recipients borrow from the dialect their trade route reached. Deterministic by seed.
pub fn run_tea_route(seed: u64) -> TeaRoute {
    let mut rng = RngSplitMix::new(seed ^ 0x7EA);
    let proto = Word::new("te".to_string(), 0, Origin::Proto);
    let mut north = proto.clone();
    north.apply_rule(
        SoundRule::Palatalization {
            from: 't', to: 'č'
        },
        40,
    );
    north.apply_rule(SoundRule::VowelShift { from: 'e', to: 'a' }, 55);
    let south = proto.clone();
    // The overland recipient has č; the maritime recipient has no palatals.
    let land_phonology = Phonology::western(&mut rng).with_consonant('č');
    let sea_phonology = Phonology::western(&mut rng);
    let land = borrow(&north, "Northern donor", Channel::Land, &land_phonology);
    let sea = borrow(&south, "Southern donor", Channel::Sea, &sea_phonology);
    TeaRoute {
        proto,
        north,
        south,
        land,
        sea,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_yield_two_word_shapes() {
        let route = run_tea_route(1);
        assert_eq!(route.north.form, "ča");
        assert_eq!(route.south.form, "te");
        assert_eq!(route.land.form, "ča");
        assert_eq!(route.sea.form, "te");
    }

    #[test]
    fn result_is_reproducible_for_every_seed() {
        for seed in 0..10 {
            let a = run_tea_route(seed);
            let b = run_tea_route(seed);
            assert_eq!(
                (a.land.form.clone(), a.sea.form.clone()),
                (b.land.form, b.sea.form)
            );
            assert_ne!(a.land.form, a.sea.form);
        }
    }

    #[test]
    fn missing_palatal_is_nativized() {
        let mut rng = RngSplitMix::new(2);
        let no_palatal = Phonology::western(&mut rng);
        let word = borrow(&run_tea_route(2).north, "North", Channel::Land, &no_palatal);
        assert_ne!(word.form, "ča");
        assert!(!word.form.contains('č'));
    }
}
