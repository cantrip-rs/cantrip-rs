use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), effects::this_gains_indestructible, "{2}: This creature gains indestructible until end of turn.")],
    ..oracle::AMARANTHINE_WALL
};
