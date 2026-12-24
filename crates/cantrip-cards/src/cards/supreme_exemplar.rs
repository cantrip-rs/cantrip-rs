use cantrip_api::*;
use cantrip_mechanics::champion;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[champion::AN_ELEMENTAL, champion::WHEN_THIS_LEAVES],
    ..oracle::SUPREME_EXEMPLAR
};
