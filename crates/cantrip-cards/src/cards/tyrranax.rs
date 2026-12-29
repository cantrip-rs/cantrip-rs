use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{G}: This creature gets -1/+1 until end of turn." (CR 602.2, 611.2a): only this creature, so it needs no target.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}"), effects::this_gets::<-1, 1>, "{1}{G}: This creature gets -1/+1 until end of turn.")],
    ..oracle::TYRRANAX
};
