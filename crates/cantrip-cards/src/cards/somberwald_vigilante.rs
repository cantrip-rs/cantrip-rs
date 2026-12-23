use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        effects::damage_that_creature::<1>,
        "Whenever this creature becomes blocked by a creature, this creature deals 1 damage to that creature.",
    )],
    ..oracle::SOMBERWALD_VIGILANTE
};
