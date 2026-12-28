use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}").and(SACRIFICE_THIS), effects::damage_first_target::<2>, "{R}, Sacrifice this creature: It deals 2 damage to target blocking creature.")
        .targets(&[targets::BLOCKING_CREATURE])],
    ..oracle::WAR_TORCH_GOBLIN
};
