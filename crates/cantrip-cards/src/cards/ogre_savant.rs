use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, if {U} was spent to cast it, return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])
    .condition(spent::one::<{ Mana::U as u8 }>)],
    ..oracle::OGRE_SAVANT
};
