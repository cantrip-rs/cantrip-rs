use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::venture_into_the_dungeon, "When this creature enters, venture into the dungeon."),
        ability(cost("{3}{U}"), effects::return_this_to_hand, "Displacement \u{2014} {3}{U}: Return this creature to its owner's hand."),
    ],
    ..oracle::DISPLACER_BEAST
};
