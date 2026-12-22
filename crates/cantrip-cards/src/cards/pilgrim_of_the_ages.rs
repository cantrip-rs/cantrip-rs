use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        lands::ENTERS_MAY_FETCH_BASIC_PLAINS_TO_HAND,
        ability(cost("{6}"), effects::return_this_to_hand, "{6}: Return this card from your graveyard to your hand.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::PILGRIM_OF_THE_AGES
};
