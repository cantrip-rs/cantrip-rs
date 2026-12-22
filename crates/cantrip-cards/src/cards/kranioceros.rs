use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}"), effects::this_gets::<0, 3>, "{1}{W}: This creature gets +0/+3 until end of turn.")],
    ..oracle::KRANIOCEROS
};
