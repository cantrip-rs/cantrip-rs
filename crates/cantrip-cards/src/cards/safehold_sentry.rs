use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{W}, {Q}"), effects::this_gets::<0, 2>, "{2}{W}, {Q}: This creature gets +0/+2 until end of turn.")],
    ..oracle::SAFEHOLD_SENTRY
};
