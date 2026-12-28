use cantrip_api::*;
use cantrip_mechanics::{behold, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(sacrifice(1, behold::zombie)),
        effects::damage_first_target::<2>,
        "{R}, Sacrifice a Zombie: This enchantment deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::DEADAPULT
};
