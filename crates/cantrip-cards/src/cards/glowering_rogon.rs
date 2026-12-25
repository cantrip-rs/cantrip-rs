use cantrip_api::*;
use cantrip_mechanics::amplify;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(amplify::enters::<1>),
    ..oracle::GLOWERING_ROGON
};
