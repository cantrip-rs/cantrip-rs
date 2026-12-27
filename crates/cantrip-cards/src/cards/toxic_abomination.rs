use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_lose_life::<2>, "When this creature enters, you lose 2 life."),
    ],
    ..oracle::TOXIC_ABOMINATION
};
