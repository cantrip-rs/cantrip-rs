use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        ability(
            return_to_hand(3, targets::filters::land),
            effects::return_this_to_hand,
            "Return three lands you control to their owner's hand: Return this creature to its owner's hand.",
        ),
    ],
    ..oracle::PEARL_LAKE_ANCIENT
};
