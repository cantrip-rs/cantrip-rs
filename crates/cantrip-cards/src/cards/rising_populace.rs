use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_types_you_control_dies::<{ triggers::types::CREATURE_OR_PLANESWALKER }>),
        effects::plus_one_counter_on_this,
        "Whenever another creature or planeswalker you control dies, put a +1/+1 counter on this creature.",
    )],
    ..oracle::RISING_POPULACE
};
