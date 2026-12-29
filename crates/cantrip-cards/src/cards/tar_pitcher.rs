use cantrip_api::*;
use cantrip_mechanics::{behold, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(sacrifice(1, behold::goblin)),
        effects::damage_first_target::<2>,
        "{T}, Sacrifice a Goblin: This creature deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::TAR_PITCHER
};
