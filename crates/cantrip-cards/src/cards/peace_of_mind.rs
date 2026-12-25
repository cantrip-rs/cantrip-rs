use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}").and(discard_cards(1)), |g, item| effects::gain_life(g, item, 3), "{W}, Discard a card: You gain 3 life.")],
    ..oracle::PEACE_OF_MIND
};
