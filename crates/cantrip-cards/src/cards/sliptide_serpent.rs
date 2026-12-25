use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{U}"), effects::return_this_to_hand, "{3}{U}: Return this creature to its owner's hand.")],
    ..oracle::SLIPTIDE_SERPENT
};
