use cantrip_api::*;
use cantrip_mechanics::{cleave, effects, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent [you control] to its owner's hand": cast for its cleave cost, the spell may target any nonland
/// permanent (CR 702.148a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT_YOU_CONTROL], effects::return_first_target_to_hand),
    ways: &[cleave::way(mana("{1}{U}"), "Cleave {1}{U}").targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::ALCHEMISTS_RETRIEVAL
};
