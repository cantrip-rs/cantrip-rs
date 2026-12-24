use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When another creature enters, return this creature to its owner's hand." (CR 603.6a, 400.7): any creature entering under
/// any player's control, not this one.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::ANOTHER_CREATURE_ENTERS, effects::return_this_to_hand, "When another creature enters, return this creature to its owner's hand."),
    ],
    ..oracle::TIMID_DRAKE
};
