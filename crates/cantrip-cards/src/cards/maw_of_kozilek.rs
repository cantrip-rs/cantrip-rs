use cantrip_api::*;
use cantrip_mechanics::{devoid, effects};
use cantrip_oracle as oracle;

/// "{C}: This creature gets +2/-2 until end of turn." (CR 611.2a): the change lasts until the cleanup step, and the {C} part of the cost
/// needs a colorless source (CR 107.4). Devoid is colorless (CR 702.114a), so the creature's toughness drops by two each time.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(cost("{C}"), effects::this_gets::<2, -2>, "{C}: This creature gets +2/-2 until end of turn.")],
    ..oracle::MAW_OF_KOZILEK
};
