use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{B}"), effects::this_gets::<2, 2>, "{2}{B}: This creature gets +2/+2 until end of turn.")],
    ..oracle::ZOF_SHADE
};
