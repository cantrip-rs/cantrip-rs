use cantrip_api::*;
use cantrip_mechanics::{combat::tap_any_number_of_creatures_then_grow, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        tap_any_number_of_creatures_then_grow,
        "Whenever this creature attacks, you may tap any number of untapped creatures you control. This creature gets +1/+1 until end of turn for each creature tapped this way.",
    )],
    ..oracle::SIEGE_STRIKER
};
