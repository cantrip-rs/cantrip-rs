use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP), effects::damage_first_target::<1>, "{1}, {T}: This artifact deals 1 damage to target opponent or planeswalker.")
        .targets(&[targets::OPPONENT_OR_PLANESWALKER])],
    ..oracle::RAZORTIP_WHIP
};
