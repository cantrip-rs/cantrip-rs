use cantrip_api::*;
use cantrip_mechanics::bolster;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{W}"), bolster::effect::<1>, "{2}{W}: Bolster 1.")],
    ..oracle::ECHOES_OF_THE_KIN_TREE
};
