use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_EXPLORES,
        effects::plus_one_counter_on_this_and_gain_life::<3>,
        "Whenever a creature you control explores, put a +1/+1 counter on this creature and you gain 3 life.",
    )],
    ..oracle::WILDGROWTH_WALKER
};
