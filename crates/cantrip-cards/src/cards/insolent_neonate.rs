use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Menace (This creature can't be blocked except by two or more creatures.)",
    ],
    abilities: &[
        ability(
        discard_cards(1).and(SACRIFICE_THIS),
        |g, item| effects::draw(g, item, 1),
        "Discard a card, Sacrifice this creature: Draw a card.",
    ),
    ],
    ..oracle::INSOLENT_NEONATE
};
