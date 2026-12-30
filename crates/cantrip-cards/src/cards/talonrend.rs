use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{U/R}: This creature gets +1/-1 until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U/R}"), effects::this_gets::<1, -1>, "{U/R}: This creature gets +1/-1 until end of turn.")],
    ..oracle::TALONREND
};
