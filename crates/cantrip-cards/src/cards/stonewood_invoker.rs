use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{7}{G}"), effects::this_gets::<5, 5>, "{7}{G}: This creature gets +5/+5 until end of turn.")],
    ..oracle::STONEWOOD_INVOKER
};
