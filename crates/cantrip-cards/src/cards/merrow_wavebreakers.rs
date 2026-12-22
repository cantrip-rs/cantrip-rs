use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}, {Q}"), effects::this_gains_flying, "{1}{U}, {Q}: This creature gains flying until end of turn.")],
    ..oracle::MERROW_WAVEBREAKERS
};
