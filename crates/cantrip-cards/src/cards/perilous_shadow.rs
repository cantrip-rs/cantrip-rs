use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{B}"), effects::this_gets::<2, 2>, "{1}{B}: This creature gets +2/+2 until end of turn.")],
    ..oracle::PERILOUS_SHADOW
};
