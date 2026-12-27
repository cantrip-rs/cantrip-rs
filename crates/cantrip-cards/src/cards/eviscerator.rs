use cantrip_api::*;
use cantrip_mechanics::{effects, protection};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::White as u8 }>("Protection from white"),
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_lose_life::<5>, "When this creature enters, you lose 5 life."),
    ],
    ..oracle::EVISCERATOR
};
