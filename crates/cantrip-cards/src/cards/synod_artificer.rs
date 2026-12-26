use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // X target artifacts: each slot is counted by the X announced, and asked once it is (CR 601.2b-c, 602.2b).
    abilities: &[
        ability(cost("{X}, {T}"), effects::tap_targets, "{X}, {T}: Tap X target noncreature artifacts.")
            .targets(&[targets::NONCREATURE_ARTIFACT.counted()]),
        ability(cost("{X}, {T}"), effects::untap_targets, "{X}, {T}: Untap X target noncreature artifacts.")
            .targets(&[targets::NONCREATURE_ARTIFACT.counted()]),
    ],
    ..oracle::SYNOD_ARTIFICER
};
