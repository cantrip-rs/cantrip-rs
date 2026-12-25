use cantrip_api::*;
use cantrip_mechanics::{exchange, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exchange::control_of_two_targets,
        "When this creature enters, exchange control of target land you control and target land an opponent controls.",
    )
    .targets(&[targets::LAND_YOU_CONTROL, targets::LAND_AN_OPPONENT_CONTROLS])],
    ..oracle::VEDALKEN_PLOTTER
};
