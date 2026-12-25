use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::damage_first_target::<2>, "When this creature enters, if {R} was spent to cast it, it deals 2 damage to any target.")
        .targets(&[targets::ANY])
        .condition(spent::one::<{ Mana::R as u8 }>)],
    ..oracle::STEAMCORE_WEIRD
};
