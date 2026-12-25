use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{U}: Return this creature to its owner's hand." (CR 602.1).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}"), effects::return_this_to_hand, "{U}: Return this creature to its owner's hand.")],
    ..oracle::DARTING_MERFOLK
};
