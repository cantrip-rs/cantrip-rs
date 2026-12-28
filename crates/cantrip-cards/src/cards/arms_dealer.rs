use cantrip_api::*;
use cantrip_mechanics::{behold, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(sacrifice(1, behold::goblin)),
        effects::damage_first_target::<4>,
        "{1}{R}, Sacrifice a Goblin: This creature deals 4 damage to target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ARMS_DEALER
};
