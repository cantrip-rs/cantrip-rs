use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::destroy_first_target,
            "When this creature exploits a creature, destroy target creature you don't control with mana value 3 or less.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS_WITH_MANA_VALUE_3_OR_LESS]),
    ],
    ..oracle::LOATHSOME_CURATOR
};
