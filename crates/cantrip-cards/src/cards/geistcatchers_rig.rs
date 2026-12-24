use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_damage_first_target::<4>,
        "When this creature enters, you may have it deal 4 damage to target creature with flying.",
    )
    .targets(&[targets::CREATURE_WITH_FLYING])],
    ..oracle::GEISTCATCHERS_RIG
};
