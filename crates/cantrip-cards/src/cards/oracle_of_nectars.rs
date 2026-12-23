use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}").and(TAP), effects::gain_x_life, "{X}, {T}: You gain X life.")],
    ..oracle::ORACLE_OF_NECTARS
};
