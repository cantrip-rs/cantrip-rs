use cantrip_api::*;
use cantrip_mechanics::{effects, rampage, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
            regenerate::this_effect,
            "Whenever this creature becomes blocked, regenerate it.",
        ),
        ability(cost("{3}"), effects::this_gets::<1, 0>, "{3}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::DUSKWORKER
};
