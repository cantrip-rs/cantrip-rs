use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}{G}"), effects::this_gets::<4, 4>, "{5}{G}: This creature gets +4/+4 until end of turn.")],
    ..oracle::QUILLED_WOLF
};
