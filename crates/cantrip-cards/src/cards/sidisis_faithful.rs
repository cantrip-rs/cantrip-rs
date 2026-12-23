use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::return_first_target_to_hand,
            "When this creature exploits a creature, return target creature to its owner's hand.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SIDISIS_FAITHFUL
};
