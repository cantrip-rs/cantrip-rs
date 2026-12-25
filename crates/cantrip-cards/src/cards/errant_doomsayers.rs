use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::tap_targets, "{T}: Tap target creature with toughness 2 or less.")
        .targets(&[target(targets::creature_with_toughness_at_most::<2>)])],
    ..oracle::ERRANT_DOOMSAYERS
};
