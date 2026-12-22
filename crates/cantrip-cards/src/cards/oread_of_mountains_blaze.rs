use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{R}").and(discard_cards(1)), |g, item| effects::draw(g, item, 1), "{2}{R}, Discard a card: Draw a card."),
    ],
    ..oracle::OREAD_OF_MOUNTAINS_BLAZE
};
