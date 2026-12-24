use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}"), effects::return_this_to_hand, "{1}{U}: Return this creature to its owner's hand.")],
    ..oracle::FLEETING_IMAGE
};
