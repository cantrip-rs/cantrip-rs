use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Pay 3 life: Put a +1/+1 counter on target creature." (CR 118.3, 122.1): the life is paid as a cost, before the target
    // is answered for the effect.
    abilities: &[ability(life(3), effects::plus_one_counter_on_target, "Pay 3 life: Put a +1/+1 counter on target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::UNSPEAKABLE_SYMBOL
};
