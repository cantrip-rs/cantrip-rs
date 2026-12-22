use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::loot, "{T}: Draw a card, then discard a card."),
    ],
    ..oracle::THOUGHT_COURIER
};
