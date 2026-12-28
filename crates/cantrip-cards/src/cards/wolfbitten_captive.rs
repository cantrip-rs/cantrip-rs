use cantrip_api::*;
use cantrip_mechanics::{effects, werewolves};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}{G}"),
            effects::this_gets::<4, 4>,
            "{3}{G}: This creature gets +4/+4 until end of turn. Activate only once each turn.",
        )
        .once_each_turn(),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::KRALLENHORDE_KILLER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{G}"),
            effects::this_gets::<2, 2>,
            "{1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
        )
        .once_each_turn(),
        werewolves::TRANSFORM_AFTER_NO_SPELLS,
    ],
    back: Some(&BACK),
    ..oracle::WOLFBITTEN_CAPTIVE
};
