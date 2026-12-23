use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::gain_life_amount::<3>, "When this artifact enters, you gain 3 life."),
        ability(cost("{5}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{5}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::PENDULUM_OF_PATTERNS
};
