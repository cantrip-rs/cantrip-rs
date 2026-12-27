use cantrip_api::*;
use cantrip_mechanics::{devoid, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(cost("{C}"), effects::this_gets::<1, 2>, "{C}: This creature gets +1/+2 until end of turn. Activate only once each turn.").once_each_turn()],
    ..oracle::STALKING_DRONE
};
