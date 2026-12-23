use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, effects::each_opponent_loses_2_life, "When this creature dies, each opponent loses 2 life."),
    ],
    ..oracle::TATTERED_MUMMY
};
