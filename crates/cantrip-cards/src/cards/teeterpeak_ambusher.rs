use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{R}"), effects::this_gets::<2, 0>, "{2}{R}: This creature gets +2/+0 until end of turn.")],
    ..oracle::TEETERPEAK_AMBUSHER
};
