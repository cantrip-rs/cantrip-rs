use cantrip_api::*;
use cantrip_mechanics::{echo, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{2}{G}"), "Echo {2}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(triggers::THIS_ENTERS_OR_DIES, effects::plus_one_counters_on_target::<1>, "When this creature enters or dies, put a +1/+1 counter on target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::HUNTING_MOA
};
