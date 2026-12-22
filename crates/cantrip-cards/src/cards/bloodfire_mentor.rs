use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{U}, {T}"), effects::loot, "{2}{U}, {T}: Draw a card, then discard a card."),
    ],
    ..oracle::BLOODFIRE_MENTOR
};
