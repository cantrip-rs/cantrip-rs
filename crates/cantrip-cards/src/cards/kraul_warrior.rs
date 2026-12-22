use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}{G}"), effects::this_gets::<3, 3>, "{5}{G}: This creature gets +3/+3 until end of turn.")],
    ..oracle::KRAUL_WARRIOR
};
