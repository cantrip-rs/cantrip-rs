use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP).and(SACRIFICE_THIS),
        effects::tap_targets,
        "{U}, {T}, Sacrifice this creature: Tap up to three target creatures without flying.",
    )
    .targets(&[targets::CREATURE_WITHOUT_FLYING.between(0, 3)])],
    ..oracle::WAVE_ELEMENTAL
};
