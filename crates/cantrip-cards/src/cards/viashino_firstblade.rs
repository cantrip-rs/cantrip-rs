use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::this_gets::<2, 2>,
        "When this creature enters, it gets +2/+2 until end of turn.",
    )],
    ..oracle::VIASHINO_FIRSTBLADE
};
