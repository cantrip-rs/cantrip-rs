use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, each player discards a card." Flying is a core keyword (CR 702.9), carried by the oracle.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::each_player_discards_a_card, "When this creature dies, each player discards a card.")],
    ..oracle::SERUM_RAKER
};
