use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(TAP), effects::tap_targets, "{2}, {T}: Tap target artifact or creature.")
        .targets(&[targets::ARTIFACT_OR_CREATURE])],
    ..oracle::PACIFICATION_ARRAY
};
