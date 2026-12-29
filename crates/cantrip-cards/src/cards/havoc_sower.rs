use cantrip_api::*;
use cantrip_mechanics::{devoid, effects};
use cantrip_oracle as oracle;

/// "{1}{C}: This creature gets +2/+1 until end of turn." (CR 611.2a): the pump lasts until the cleanup step, and the {C} part of the cost
/// needs a colorless source (CR 107.4). Devoid is colorless (CR 702.114a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(cost("{1}{C}"), effects::this_gets::<2, 1>, "{1}{C}: This creature gets +2/+1 until end of turn.")],
    ..oracle::HAVOC_SOWER
};
