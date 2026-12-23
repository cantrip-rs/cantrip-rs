use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, target opponent discards a card at random." (CR 701.9b, 603.10a): the opponent targeted as the trigger
/// goes on the stack; nothing if that opponent is no longer a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::target_player_discards_at_random::<1>, "When this creature dies, target opponent discards a card at random.")
        .targets(&[targets::OPPONENT])],
    ..oracle::BLACK_CAT
};
