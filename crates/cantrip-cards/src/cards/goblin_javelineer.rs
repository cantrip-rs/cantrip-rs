use cantrip_api::*;
use cantrip_mechanics::{effects, rampage, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::damage_first_target::<1>,
        "Whenever this creature becomes blocked, it deals 1 damage to target creature blocking it.",
    )
    .targets(&[targets::CREATURE_BLOCKING_SOURCE])],
    ..oracle::GOBLIN_JAVELINEER
};
