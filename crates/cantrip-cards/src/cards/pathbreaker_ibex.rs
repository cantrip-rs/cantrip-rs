use cantrip_api::*;
use cantrip_mechanics::{greatest_power, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        greatest_power::creatures_you_control_gain_trample_and_get_plus_the_greatest_power,
        "Whenever this creature attacks, creatures you control gain trample and get +X/+X until end of turn, where X is the greatest power among creatures you control.",
    )],
    ..oracle::PATHBREAKER_IBEX
};
