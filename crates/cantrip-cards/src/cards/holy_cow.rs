use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::gain_life_and_scry::<2, 1>,
        "When this creature enters, you gain 2 life and scry 1.",
    )],
    ..oracle::HOLY_COW
};
