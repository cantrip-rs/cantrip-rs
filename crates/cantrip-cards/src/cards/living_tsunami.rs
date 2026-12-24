use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, sacrifice this creature unless you return a land you control to its owner's hand."
        // (CR 603.2, 118.12): the return is the payment; with no land to return, or the payment declined, it is sacrificed.
        triggered(
            triggers::YOUR_UPKEEP,
            |g, item| effects::sacrifice_this_unless_pay(g, item, Cost::return_to_hand(1, targets::filters::land)),
            "At the beginning of your upkeep, sacrifice this creature unless you return a land you control to its owner's hand.",
        ),
    ],
    ..oracle::LIVING_TSUNAMI
};
