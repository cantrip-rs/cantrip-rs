use cantrip_api::*;
use cantrip_mechanics::fading;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<2>),
    abilities: &[fading::upkeep("At the beginning of your upkeep, remove a fade counter from Skyshroud Ridgeback. If you can't, sacrifice it.")],
    ..oracle::SKYSHROUD_RIDGEBACK
};
