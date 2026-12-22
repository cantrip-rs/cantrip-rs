use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::draw_then_discard::<2, 3>, "When this creature enters, draw two cards, then discard three cards."),
    ],
    ..oracle::BAZAAR_TRADEMAGE
};
