use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{G}"), effects::this_gets::<1, -2>, "{G}: This creature gets +1/-2 until end of turn.")],
    ..oracle::YAVIMAYA_ANCIENTS
};
