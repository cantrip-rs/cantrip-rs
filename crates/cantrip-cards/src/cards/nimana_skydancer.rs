use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent mills two cards." (CR 701.17a, 608.2b): the target is an opponent of the
/// controller, so the controller cannot choose itself. Flash and flying are on the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::target_player_mills::<2>, "When this creature enters, target opponent mills two cards.")
        .targets(&[targets::OPPONENT])],
    ..oracle::NIMANA_SKYDANCER
};
