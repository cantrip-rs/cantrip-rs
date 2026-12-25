use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), effects::untap_targets, "{2}: Untap target artifact creature.")
        .targets(&[targets::ARTIFACT_CREATURE])],
    ..oracle::VOLTAIC_CONSTRUCT
};
