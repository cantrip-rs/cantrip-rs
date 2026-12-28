use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS_OR_DIES, effects::exile_first_target, "When this creature enters or dies, exile target permanent.")
        .targets(&[targets::PERMANENT])],
    ..oracle::ASHEN_RIDER
};
