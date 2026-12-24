use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, target opponent discards a card." (CR 701.9a, 603.10a): the opponent is the trigger's target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::target_player_discards::<1>, "When this creature dies, target opponent discards a card.")
        .targets(&[targets::OPPONENT])],
    ..oracle::DEADBRIDGE_SHAMAN
};
