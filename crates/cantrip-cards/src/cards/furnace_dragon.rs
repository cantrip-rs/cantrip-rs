use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, history, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[triggered(
        THIS_ENTERS,
        effects::exile_all_artifacts,
        "When this creature enters, if you cast it from your hand, exile all artifacts.",
    )
    .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::FURNACE_DRAGON
};
