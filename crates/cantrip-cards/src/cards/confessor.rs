use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player discards a card, you may gain 1 life." (CR 701.9a, 603.2): each card of a discard is its own event, so this
/// triggers once for each card, the controller's own discards included.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::A_PLAYER_DISCARDS, effects::may_gain_1_life, "Whenever a player discards a card, you may gain 1 life.")],
    ..oracle::CONFESSOR
};
