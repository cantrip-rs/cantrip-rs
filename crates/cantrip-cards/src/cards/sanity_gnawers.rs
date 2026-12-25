use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target player discards a card at random." (CR 701.9): the card is chosen at random, not by its
/// owner; nothing if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::target_player_discards_at_random::<1>, "When this creature enters, target player discards a card at random.")
        .targets(&[targets::PLAYER])],
    ..oracle::SANITY_GNAWERS
};
