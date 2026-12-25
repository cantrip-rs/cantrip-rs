use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target player discards two cards." (CR 701.9): their choice, discarded together; nothing if the
/// target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::target_player_discards::<2>, "When this creature enters, target player discards two cards.")
        .targets(&[targets::PLAYER])],
    ..oracle::ABYSSAL_HORROR
};
