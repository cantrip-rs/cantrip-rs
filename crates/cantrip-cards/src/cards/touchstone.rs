use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::tap_targets, "{T}: Tap target artifact you don't control.")
        .targets(&[targets::ARTIFACT_YOU_DONT_CONTROL])],
    ..oracle::TOUCHSTONE
};
