use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{U}"), effects::proliferate, "{3}{U}: Proliferate.")],
    ..oracle::VIRAL_DRAKE
};
