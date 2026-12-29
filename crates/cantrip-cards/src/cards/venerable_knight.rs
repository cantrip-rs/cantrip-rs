use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::plus_one_counter_on_target,
        "When this creature dies, put a +1/+1 counter on target Knight you control.",
    )
    .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>)])],
    ..oracle::VENERABLE_KNIGHT
};
