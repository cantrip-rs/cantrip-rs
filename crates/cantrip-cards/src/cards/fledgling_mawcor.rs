use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to any target" (CR 120.3), chosen on activation: the {T} cost taps it. Morph {U}{U}
/// (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{U}{U}")), "Morph {U}{U}")],
    abilities: &[ability(
        TAP,
        effects::damage_first_target::<1>,
        "{T}: This creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::FLEDGLING_MAWCOR
};
