use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B/P}"), effects::this_gains_infect, "{B/P}: This creature gains infect until end of turn.")],
    ..oracle::PESTILENT_SOULEATER
};
