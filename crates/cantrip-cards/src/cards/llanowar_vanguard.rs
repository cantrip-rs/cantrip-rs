use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::this_gets::<0, 4>, "{T}: This creature gets +0/+4 until end of turn.")],
    ..oracle::LLANOWAR_VANGUARD
};
