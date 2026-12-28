use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards a card at random" (CR 701.9b): the card is picked at random from its hand, not chosen by the target.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards_at_random::<1>),
    ..oracle::SPECTERS_WAIL
};
