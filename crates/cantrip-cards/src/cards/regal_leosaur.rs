use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{1}{R/W}{R/W}"), "Mutate {1}{R/W}{R/W}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::other_creatures_you_control_get::<2, 1>, "Whenever this creature mutates, other creatures you control get +2/+1 until end of turn.")],
    ..oracle::REGAL_LEOSAUR
};
