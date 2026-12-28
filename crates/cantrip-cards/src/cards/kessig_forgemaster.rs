use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, werewolves};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
            effects::damage_that_creature::<2>,
            "Whenever this creature blocks or becomes blocked by a creature, this creature deals 2 damage to that creature.",
        ),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::FLAMEHEART_WEREWOLF
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
            effects::damage_that_creature::<1>,
            "Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature.",
        ),
        werewolves::TRANSFORM_AFTER_NO_SPELLS,
    ],
    back: Some(&BACK),
    ..oracle::KESSIG_FORGEMASTER
};
