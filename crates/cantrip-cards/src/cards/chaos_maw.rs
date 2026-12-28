use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::damage_each_other_creature::<3>,
        "When this creature enters, it deals 3 damage to each other creature.",
    )],
    ..oracle::CHAOS_MAW
};
