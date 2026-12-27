use cantrip_api::*;
use cantrip_mechanics::{devoid, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(cost("{C}"), effects::this_gains_deathtouch, "{C}: This creature gains deathtouch until end of turn.")],
    ..oracle::SLAUGHTER_DRONE
};
