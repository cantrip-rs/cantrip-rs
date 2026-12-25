use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{U}").and(discard_cards(1)), effects::draw_a_card, "{1}{U}, Discard a card: Draw a card."),
        ability(cost("{1}{U}").and(SACRIFICE_THIS), effects::draw_a_card, "{1}{U}, Sacrifice this enchantment: Draw a card."),
    ],
    ..oracle::COMPULSION
};
