use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::may_destroy_first_target, "When this creature enters, you may destroy target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::BATTERHORN
};
