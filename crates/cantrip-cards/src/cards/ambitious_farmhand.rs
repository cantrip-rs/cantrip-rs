use cantrip_api::*;
use cantrip_mechanics::{coven, effects, lands};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    ..oracle::SEASONED_CATHAR
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        lands::ENTERS_MAY_FETCH_BASIC_PLAINS_TO_HAND,
        // "Coven — {1}{W}{W}: Transform this creature. Activate only if you control three or more creatures with different powers."
        ability(
                cost("{1}{W}{W}"),
                effects::transform_self,
                "Coven — {1}{W}{W}: Transform this creature. Activate only if you control three or more creatures with different powers.",
            )
            .condition(coven::you_control_asked),
    ],
    back: Some(&BACK),
    ..oracle::AMBITIOUS_FARMHAND
};
