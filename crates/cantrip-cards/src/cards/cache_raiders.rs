use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return a permanent you control to its owner's hand." (CR 603.2)
        triggered(triggers::YOUR_UPKEEP, effects::return_any_permanent_you_control_to_hand, "At the beginning of your upkeep, return a permanent you control to its owner's hand."),
    ],
    ..oracle::CACHE_RAIDERS
};
