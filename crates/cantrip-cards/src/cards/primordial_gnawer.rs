use cantrip_api::*;
use cantrip_mechanics::{discover, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, discover::discover_n::<3>, "When this creature dies, discover 3.")],
    ..oracle::PRIMORDIAL_GNAWER
};
