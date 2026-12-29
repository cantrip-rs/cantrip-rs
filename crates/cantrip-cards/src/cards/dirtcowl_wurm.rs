use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_PLAYS_A_LAND,
        effects::plus_one_counter_on_this,
        "Whenever an opponent plays a land, put a +1/+1 counter on this creature.",
    )],
    ..oracle::DIRTCOWL_WURM
};
