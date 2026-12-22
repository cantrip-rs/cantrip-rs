use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying (This creature can't be blocked except by creatures with flying or reach.)",
    ],
    abilities: &[
        triggered(
        THIS_ENTERS,
        effects::plus_one_counter_on_each_other_creature_you_control,
        "When The Falcon enters, put a +1/+1 counter on each other creature you control.",
    ),
    ],
    ..oracle::THE_FALCON_SAM_WILSON
};
