use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BLOCKS,
        effects::damage_first_target::<1>,
        "Whenever this creature blocks, it deals 1 damage to target attacking creature.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::ELITE_JAVELINEER
};
