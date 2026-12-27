use cantrip_api::*;
use cantrip_mechanics::{cleave, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target [attacking] creature": cast for its cleave cost, the spell may target any creature (CR 702.148a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], effects::destroy_first_target),
    ways: &[cleave::way(mana("{5}{W}"), "Cleave {5}{W}").targets(&[targets::CREATURE])],
    ..oracle::FIERCE_RETRIBUTION
};
