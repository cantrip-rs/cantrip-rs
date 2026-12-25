use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, each player discards their hand." (CR 701.9a, 603.10a): the whole hands of every player, the
/// creature's controller included, go together; nobody chooses.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::each_player_discards_their_hand, "When this creature dies, each player discards their hand.")],
    ..oracle::MINDSLICER
};
