use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(sacrifice(1, targets::filters::another_creature)), effects::damage_first_target::<1>, "{1}, Sacrifice another creature: This creature deals 1 damage to any target.")
        .targets(&[targets::ANY])],
    ..oracle::BLAZING_HELLHOUND
};
