use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(sacrifice(1, targets::filters::zombie)),
        effects::damage_first_target::<2>,
        "{R}, Sacrifice a Zombie: This enchantment deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::DEADAPULT
};
