use cantrip_api::*;
use cantrip_mechanics::{effects, exploit};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::scry_then_draw::<1>,
            "When this creature exploits a creature, scry 1, then draw a card.",
        ),
    ],
    ..oracle::STITCHED_ASSISTANT
};
