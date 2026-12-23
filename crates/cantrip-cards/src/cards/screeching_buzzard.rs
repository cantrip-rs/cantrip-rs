use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, each opponent discards a card." Flying is a core keyword (CR 702.9), carried by the oracle.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::each_opponent_discards_a_card, "When this creature dies, each opponent discards a card.")],
    ..oracle::SCREECHING_BUZZARD
};
