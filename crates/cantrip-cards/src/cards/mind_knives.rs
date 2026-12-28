use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards a card at random" (CR 701.9b): the card is picked at random from its hand, not chosen by the opponent.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_player_discards_at_random::<1>),
    ..oracle::MIND_KNIVES
};
