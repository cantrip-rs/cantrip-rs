use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BLOCKS,
        effects::this_gets::<0, 2>,
        "Whenever this creature blocks, it gets +0/+2 until end of turn.",
    )],
    ..oracle::SUSTAINER_OF_THE_REALM
};
