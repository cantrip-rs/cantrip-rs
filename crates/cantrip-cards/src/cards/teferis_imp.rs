use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_PHASES_OUT, effects::discard_a_card, "Whenever this creature phases out, discard a card."),
        triggered(triggers::THIS_PHASES_IN, effects::draw_a_card, "Whenever this creature phases in, draw a card."),
    ],
    ..oracle::TEFERIS_IMP
};
