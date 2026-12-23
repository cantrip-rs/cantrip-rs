use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of the end step, return this creature to its owner's hand." Every end step, any player's (CR 513.1,
/// 603.2): it is back in hand after the turn it was cast, haste or not. Returned only while it is on the battlefield (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EACH_END_STEP, effects::return_this_to_hand, "At the beginning of the end step, return this creature to its owner's hand."),
    ],
    ..oracle::VIASHINO_SANDSTALKER
};
