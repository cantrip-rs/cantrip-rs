use cantrip_api::*;
use cantrip_mechanics::{boast, effects, targets};
use cantrip_oracle as oracle;

/// "Boast — {1}{R}: This creature deals 1 damage to any target." (Activate only if this creature attacked this turn and only
/// once each turn.) The damage is Shivan Hellkite's `damage_first_target`, aimed at any target; the timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}{R}: This creature deals 1 damage to any target. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}{R}"),
        &[targets::ANY],
        effects::damage_first_target::<1>,
    )],
    ..oracle::HAGI_MOB
};
