use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        ability(cost("{U}").and(TAP), effects::loot, "{U}, {T}: Draw a card, then discard a card."),
    ],
    ..oracle::FRONTLINE_SAGE
};
