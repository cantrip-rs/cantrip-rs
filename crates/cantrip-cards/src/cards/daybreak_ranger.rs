use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, werewolves};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}").and(TAP), fight::this_fights_first_target, "{R}, {T}: This creature fights target creature.").targets(&[targets::CREATURE]),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::NIGHTFALL_PREDATOR
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::damage_first_target::<2>, "{T}: This creature deals 2 damage to target creature with flying.")
            .targets(&[targets::CREATURE_WITH_FLYING]),
        werewolves::TRANSFORM_AFTER_NO_SPELLS,
    ],
    back: Some(&BACK),
    ..oracle::DAYBREAK_RANGER
};
