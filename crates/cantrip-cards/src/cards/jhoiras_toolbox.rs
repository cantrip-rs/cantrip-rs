use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), regenerate::target_effect, "{2}: Regenerate target artifact creature.")
        .targets(&[targets::ARTIFACT_CREATURE])],
    ..oracle::JHOIRAS_TOOLBOX
};
