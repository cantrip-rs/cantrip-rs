use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{G}"), effects::this_gets::<2, 2>, "{3}{G}: This creature gets +2/+2 until end of turn.")],
    ..oracle::IRIDESCENT_BLADEMASTER
};
