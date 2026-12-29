use cantrip_api::*;
use cantrip_mechanics::{devoid, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(cost("{C}"), effects::this_gets_and_gains_menace::<1, 0>, "{C}: This creature gets +1/+0 and gains menace until end of turn.")],
    ..oracle::KOZILEKS_SHRIEKER
};
