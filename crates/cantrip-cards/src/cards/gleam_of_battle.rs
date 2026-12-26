use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ATTACKS,
        effects::plus_one_counter_on_that_permanent,
        "Whenever a creature you control attacks, put a +1/+1 counter on it.",
    )],
    ..oracle::GLEAM_OF_BATTLE
};
