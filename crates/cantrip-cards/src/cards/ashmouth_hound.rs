use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
        effects::damage_that_creature::<1>,
        "Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature.",
    ),
    ],
    ..oracle::ASHMOUTH_HOUND
};
