use cantrip_api::*;
use cantrip_mechanics::{effects, renown, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        renown::renown::<1>("Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)"),
        triggered(
            when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
            effects::damage_that_creature::<2>,
            "Whenever this creature becomes blocked by a creature, it deals 2 damage to that creature.",
        ),
    ],
    ..oracle::ACOLYTE_OF_THE_INFERNO
};
