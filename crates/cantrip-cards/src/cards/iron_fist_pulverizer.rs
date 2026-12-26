use cantrip_api::*;
use cantrip_mechanics::{effects, flurry, targets};
use cantrip_oracle as oracle;

/// "This creature deals 2 damage to target opponent. Scry 1." (CR 120.3, 701.22a): with the one target illegal the ability does neither
/// (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[flurry::trigger(
        "Whenever you cast your second spell each turn, this creature deals 2 damage to target opponent. Scry 1.",
        effects::damage_first_target_then_scry::<2, 1>,
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::IRON_FIST_PULVERIZER
};
