use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            |g, item| effects::draw(g, item, 1),
            "Whenever this creature attacks, draw a card.",
        ),
    ],
    ..oracle::LIBRARY_LARCENIST
};
