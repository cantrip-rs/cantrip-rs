use cantrip_api::*;
use cantrip_mechanics::champion;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[champion::A_CREATURE, champion::WHEN_THIS_LEAVES],
    ..oracle::CHANGELING_BERSERKER
};
