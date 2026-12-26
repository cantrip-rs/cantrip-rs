use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}"), effects::this_gains_infect, "{B}: This creature gains infect until end of turn.")],
    ..oracle::VECTOR_ASP
};
