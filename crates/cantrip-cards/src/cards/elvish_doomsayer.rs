use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, each opponent discards a card." (CR 701.9, 603.10a): the opponents choose in turn order.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::each_opponent_discards_a_card, "When this creature dies, each opponent discards a card.")],
    ..oracle::ELVISH_DOOMSAYER
};
