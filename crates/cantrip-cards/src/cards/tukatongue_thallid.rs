use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_a_saproling,
        "When this creature dies, create a 1/1 green Saproling creature token.",
    )],
    ..oracle::TUKATONGUE_THALLID
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
