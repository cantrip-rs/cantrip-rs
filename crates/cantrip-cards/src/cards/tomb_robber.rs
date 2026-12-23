use cantrip_api::*;
use cantrip_mechanics::explore;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(discard_cards(1)), |g, item| explore(g, item.object), "{1}, Discard a card: This creature explores.")],
    ..oracle::TOMB_ROBBER
};
