use cantrip_api::*;
use cantrip_mechanics::{bolster, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, bolster::effect::<2>, "When this creature dies, bolster 2.")],
    ..oracle::ABZAN_SKYCAPTAIN
};
