use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{U}").and(discard_cards(1)), |g, item| effects::draw(g, item, 1), "{1}{U}, Discard a card: Draw a card."),
    ],
    ..oracle::MENTAL_DISCIPLINE
};
