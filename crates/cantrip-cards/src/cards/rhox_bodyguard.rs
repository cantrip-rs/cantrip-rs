use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        triggered(triggers::THIS_ENTERS, effects::gain_three_life, "When this creature enters, you gain 3 life."),
    ],
    ..oracle::RHOX_BODYGUARD
};
