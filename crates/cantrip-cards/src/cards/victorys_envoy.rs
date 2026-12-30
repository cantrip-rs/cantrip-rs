use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, put a +1/+1 counter on each other creature you control." (CR 122.1, 503.1): the creatures
/// the controller controls as the ability resolves, not this one.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::plus_one_counter_on_each_other_creature_you_control,
        "At the beginning of your upkeep, put a +1/+1 counter on each other creature you control.",
    )],
    ..oracle::VICTORYS_ENVOY
};
