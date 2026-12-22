use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{U}").and(TAP), effects::loot, "{3}{U}, {T}: Draw a card, then discard a card."),
    ],
    ..oracle::RESEARCH_ASSISTANT
};
