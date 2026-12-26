use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{U}")), "Morph {1}{U}")],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, effects::change_first_target, "When this creature is turned face up, change the target of target spell or ability with a single target.")
        .targets(&[targets::SPELL_OR_ABILITY_WITH_A_SINGLE_TARGET])],
    ..oracle::WILLBENDER
};
