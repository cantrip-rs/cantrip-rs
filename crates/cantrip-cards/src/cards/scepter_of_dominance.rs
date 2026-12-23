use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}").and(TAP), effects::tap_targets, "{W}, {T}: Tap target permanent.")
        .targets(&[targets::PERMANENT])],
    ..oracle::SCEPTER_OF_DOMINANCE
};
