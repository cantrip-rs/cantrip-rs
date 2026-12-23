use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::loot, "Sacrifice this creature: Draw a card, then discard a card.")],
    ..oracle::HAPLESS_RESEARCHER
};
