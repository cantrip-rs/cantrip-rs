use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::proliferate, "When this creature dies, proliferate.")],
    ..oracle::CORE_PROWLER
};
