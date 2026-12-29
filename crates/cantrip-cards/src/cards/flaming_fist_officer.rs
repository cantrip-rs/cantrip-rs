use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_LEAVES,
        effects::plus_one_counter_on_this,
        "Whenever another creature you control leaves the battlefield, put a +1/+1 counter on this creature.",
    )],
    ..oracle::FLAMING_FIST_OFFICER
};
