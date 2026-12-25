use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::tap_all_other_creatures,
        "When this creature enters, tap all other creatures.",
    )],
    ..oracle::SHRIEKING_MOGG
};
