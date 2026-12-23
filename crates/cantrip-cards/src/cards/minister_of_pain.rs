use cantrip_api::*;
use cantrip_mechanics::{effects, exploit};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::creatures_your_opponents_control_get::<-1, -1>,
            "When this creature exploits a creature, creatures your opponents control get -1/-1 until end of turn.",
        ),
    ],
    ..oracle::MINISTER_OF_PAIN
};
