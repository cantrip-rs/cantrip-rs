use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}"), effects::plus_one_counter_on_this, "{3}: Put a +1/+1 counter on this creature."),
    ],
    ..oracle::SLEDDING_OTTER_PENGUIN
};
