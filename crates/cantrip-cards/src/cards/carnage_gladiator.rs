use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, triggers::a_creature_blocks),
            effects::lose_life_subject_controller::<1>,
            "Whenever a creature blocks, that creature's controller loses 1 life.",
        ),
        ability(cost("{1}{B}{R}"), regenerate::this_effect, "{1}{B}{R}: Regenerate this creature."),
    ],
    ..oracle::CARNAGE_GLADIATOR
};
