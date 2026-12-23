use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player plays a land, return this creature to its owner's hand." (CR 603.2, 305.1): any player's land, its
/// controller's or an opponent's. Returned only while it is on the battlefield (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::A_PLAYER_PLAYS_A_LAND, effects::return_this_to_hand, "Whenever a player plays a land, return this creature to its owner's hand."),
    ],
    ..oracle::PANGOSAUR
};
