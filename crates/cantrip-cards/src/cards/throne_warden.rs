use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, if you're the monarch, put a +1/+1 counter on this creature." (CR 726.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        effects::plus_one_counter_on_this,
        "At the beginning of your end step, if you're the monarch, put a +1/+1 counter on this creature.",
    )
    .condition(monarch::you_are_the_monarch)],
    ..oracle::THRONE_WARDEN
};
