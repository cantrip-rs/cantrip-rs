use cantrip_api::*;
use cantrip_mechanics::{devoid, effects};
use cantrip_oracle as oracle;

/// "{3}{C}: Draw a card." (CR 602.1, 602.2): the {C} in the cost is colorless mana (CR 107.4), so the ability can be paid only
/// with colorless mana. Devoid (CR 702.114a) makes the creature itself colorless.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(cost("{3}{C}"), effects::draw_a_card, "{3}{C}: Draw a card.")],
    ..oracle::PROPHET_OF_DISTORTION
};
