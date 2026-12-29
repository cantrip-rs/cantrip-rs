use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "{C}, {T}: Tap target creature.": the {C} and the tap are the cost, and the target creature is tapped. Only colorless mana
/// pays the {C}, so coloured mana does not.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(cost("{C}").and(TAP), effects::tap_targets, "{C}, {T}: Tap target creature.").targets(&[targets::CREATURE])],
    ..oracle::BLINDING_DRONE
};
