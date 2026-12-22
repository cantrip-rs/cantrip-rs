use cantrip_api::*;
use cantrip_mechanics::{effects, exert, targets, triggers::YOU_EXERT_A_CREATURE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exert::may_exert_as_it_attacks("You may exert this creature as it attacks."),
        triggered(YOU_EXERT_A_CREATURE, effects::tap_targets, "Whenever you exert a creature, tap target creature an opponent controls.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::VIZIER_OF_THE_TRUE
};
