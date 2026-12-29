use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets};
use cantrip_oracle as oracle;

/// "{W}, {T}: Tap target creature" (CR 602.2) is an activated ability. Morph {W} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{W}")), "Morph {W}")],
    abilities: &[ability(cost("{W}").and(TAP), effects::tap_targets, "{W}, {T}: Tap target creature.").targets(&[targets::CREATURE])],
    ..oracle::WHIPCORDER
};
