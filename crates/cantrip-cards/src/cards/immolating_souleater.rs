use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R/P}"), effects::this_gets::<1, 0>, "{R/P}: This creature gets +1/+0 until end of turn.")],
    ..oracle::IMMOLATING_SOULEATER
};
