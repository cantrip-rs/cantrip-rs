use cantrip_api::*;
use cantrip_mechanics::library::look_for_an_artifact;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            look_for_an_artifact::<4>,
            "When this creature enters, look at the top four cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
        ),
        triggered(
            triggers::ARTIFACT_YOU_CONTROL_ENTERS,
            effects::plus_one_counter_on_this,
            "Whenever one or more artifacts you control enter, put a +1/+1 counter on this creature. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1)
        .once_per_batch(),
    ],
    ..oracle::INGENIOUS_SMITH
};
