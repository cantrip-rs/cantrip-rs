use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}, {T}"), regenerate::target_effect, "{3}, {T}: Regenerate target artifact creature.")
        .targets(&[targets::ARTIFACT_CREATURE])],
    ..oracle::CLOCKWORK_GNOMES
};
