use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(sacrifice(1, targets::filters::artifact)), effects::damage_each_opponent_n::<2>, "{T}, Sacrifice an artifact: This creature deals 2 damage to each opponent.")],
    ..oracle::EMBRAAL_GEAR_SMASHER
};
