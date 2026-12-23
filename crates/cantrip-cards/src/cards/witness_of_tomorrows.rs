use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{U}"), effects::scry_one, "{3}{U}: Scry 1.")],
    ..oracle::WITNESS_OF_TOMORROWS
};
