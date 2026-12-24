use cantrip_api::*;
use cantrip_mechanics::{bolster, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, bolster::effect::<1>, "When this creature enters, bolster 1.")],
    ..oracle::SANDCRAFTER_MAGE
};
