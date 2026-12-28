use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}").and(TAP).and(sacrifice(1, targets::filters::creature)), effects::damage_first_target::<2>, "{R}, {T}, Sacrifice a creature: This creature deals 2 damage to any target.")
        .targets(&[targets::ANY])],
    ..oracle::SKIRSDAG_CULTIST
};
