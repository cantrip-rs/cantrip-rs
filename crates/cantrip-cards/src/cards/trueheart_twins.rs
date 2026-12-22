use cantrip_api::*;
use cantrip_mechanics::{effects, exert, triggers::YOU_EXERT_A_CREATURE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exert::may_exert_as_it_attacks("You may exert this creature as it attacks."),
        triggered(
            YOU_EXERT_A_CREATURE,
            effects::creatures_you_control_get::<1, 0>,
            "Whenever you exert a creature, creatures you control get +1/+0 until end of turn.",
        ),
    ],
    ..oracle::TRUEHEART_TWINS
};
