use cantrip_api::*;
use cantrip_mechanics::renown;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[renown::renown::<2>("Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two +1/+1 counters on it and it becomes renowned.)")],
    ..oracle::CITADEL_CASTELLAN
};
