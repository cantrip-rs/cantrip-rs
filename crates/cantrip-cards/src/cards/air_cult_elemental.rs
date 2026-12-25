use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, return up to one other target creature to its owner's hand.",
    )
    .targets(&[targets::OTHER_CREATURE.between(0, 1)])],
    ..oracle::AIR_CULT_ELEMENTAL
};
