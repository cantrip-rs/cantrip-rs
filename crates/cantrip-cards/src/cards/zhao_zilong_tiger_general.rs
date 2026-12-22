use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Zhao Zilong blocks, it gets +1/+1 until end of turn" (CR 603.2, 509.1h, 611.2a): the trigger is when it blocks, so
/// it is bigger for the combat damage that follows.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BLOCKS,
        effects::this_gets::<1, 1>,
        "Whenever Zhao Zilong blocks, it gets +1/+1 until end of turn.",
    )],
    ..oracle::ZHAO_ZILONG_TIGER_GENERAL
};
