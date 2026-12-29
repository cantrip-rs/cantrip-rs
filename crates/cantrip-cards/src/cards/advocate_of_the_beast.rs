use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::plus_one_counter_on_target,
        "At the beginning of your end step, put a +1/+1 counter on target Beast creature you control.",
    )
    .targets(&[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Beast) }>)])],
    ..oracle::ADVOCATE_OF_THE_BEAST
};
