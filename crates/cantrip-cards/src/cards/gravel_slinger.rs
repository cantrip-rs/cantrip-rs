use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to target attacking or blocking creature" (CR 120.3): the {T} cost taps it, and the target is
/// chosen on activation. Morph {1}{W} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{W}")), "Morph {1}{W}")],
    abilities: &[ability(
        TAP,
        effects::damage_first_target::<1>,
        "{T}: This creature deals 1 damage to target attacking or blocking creature.",
    )
    .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE])],
    ..oracle::GRAVEL_SLINGER
};
