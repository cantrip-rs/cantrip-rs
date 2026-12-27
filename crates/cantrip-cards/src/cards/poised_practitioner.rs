use cantrip_api::*;
use cantrip_mechanics::{effects, flurry};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[flurry::trigger(
        "Flurry \u{2014} Whenever you cast your second spell each turn, put a +1/+1 counter on this creature. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
        effects::plus_one_counter_on_this_and_scry::<1>,
    )],
    ..oracle::POISED_PRACTITIONER
};
