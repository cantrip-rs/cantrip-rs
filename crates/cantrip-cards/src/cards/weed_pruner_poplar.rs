use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::target_creature_gets::<-1, -1>,
        "At the beginning of your upkeep, target creature other than this creature gets -1/-1 until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::WEED_PRUNER_POPLAR
};
