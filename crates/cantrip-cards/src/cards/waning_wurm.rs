use cantrip_api::*;
use cantrip_mechanics::vanishing;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<2>),
    abilities: &[vanishing::UPKEEP, vanishing::LAST_REMOVED],
    ..oracle::WANING_WURM
};
