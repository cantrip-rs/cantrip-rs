use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::gain_life_equal_to_its_power, "When this creature enters, you gain life equal to its power.")],
    ..oracle::BOULDERBRANCH_GOLEM
};
