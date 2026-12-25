use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::may_tap_target, "When this creature enters, you may tap target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::LEONIN_SNARECASTER
};
