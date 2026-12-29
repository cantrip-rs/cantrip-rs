use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{8}"), effects::damage_first_target::<3>, "{8}: This creature deals 3 damage to any target.").targets(&[targets::ANY])],
    ..oracle::VALAKUT_INVOKER
};
