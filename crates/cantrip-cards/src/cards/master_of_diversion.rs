use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS_SUBJECT;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, tap target creature defending player controls." (CR 701.26a, 506.2, 115.1): the defending
/// player is the one this creature attacks (or the controller of the planeswalker it attacks); a creature that player does not control is refused.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS_SUBJECT, effects::tap_targets, "Whenever this creature attacks, tap target creature defending player controls.")
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    ..oracle::MASTER_OF_DIVERSION
};
