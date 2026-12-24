use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::counter_first_target,
            "When this creature exploits a creature, counter target creature spell.",
        )
        .targets(&[targets::CREATURE_SPELL]),
    ],
    ..oracle::SILUMGAR_SORCERER
};
