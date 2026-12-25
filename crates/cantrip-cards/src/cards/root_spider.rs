use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BLOCKS,
        effects::this_gets_and_gains_first_strike::<1, 0>,
        "Whenever this creature blocks, it gets +1/+0 and gains first strike until end of turn.",
    )],
    ..oracle::ROOT_SPIDER
};
