use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature phases in, target creature phases out." Any creature, this one included, so with no other on the
/// battlefield it phases itself back out (its ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_PHASES_IN, effects::target_creature_phases_out, "Whenever this creature phases in, target creature phases out.")
        .targets(&[targets::CREATURE])],
    ..oracle::SHIMMERING_EFREET
};
