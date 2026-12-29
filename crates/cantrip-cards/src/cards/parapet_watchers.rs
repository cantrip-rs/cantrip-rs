use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W/U}"), effects::this_gets::<0, 1>, "{W/U}: This creature gets +0/+1 until end of turn.")],
    ..oracle::PARAPET_WATCHERS
};
