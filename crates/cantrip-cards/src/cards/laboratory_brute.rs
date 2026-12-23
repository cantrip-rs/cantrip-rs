use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_mill::<4>, "When this creature enters, mill four cards."),
    ],
    ..oracle::LABORATORY_BRUTE
};
