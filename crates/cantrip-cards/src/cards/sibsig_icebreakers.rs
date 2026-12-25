use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, each player discards a card." (CR 701.9): every player discards together, one event.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::each_player_discards_a_card, "When this creature enters, each player discards a card.")],
    ..oracle::SIBSIG_ICEBREAKERS
};
