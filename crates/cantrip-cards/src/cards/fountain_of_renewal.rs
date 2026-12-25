use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::gain_one_life, "At the beginning of your upkeep, you gain 1 life."),
        ability(cost("{3}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{3}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::FOUNTAIN_OF_RENEWAL
};
