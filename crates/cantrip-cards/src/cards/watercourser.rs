use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{U}: This creature gets +1/-1 until end of turn." (CR 602.2, 611.2a): only this creature, so it needs no target.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}"), effects::this_gets::<1, -1>, "{U}: This creature gets +1/-1 until end of turn.")],
    ..oracle::WATERCOURSER
};
