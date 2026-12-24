use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each end step, each player discards their hand." (CR 701.9, 513.1): every player's hand is discarded
/// together, with no choice and no draw. It triggers once in each turn's end step, whoever's turn it is.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::EACH_END_STEP, effects::each_player_discards_their_hand, "At the beginning of each end step, each player discards their hand.")],
    ..oracle::SIRE_OF_INSANITY
};
