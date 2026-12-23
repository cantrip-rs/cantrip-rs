use cantrip_api::*;
use cantrip_mechanics::{regenerate, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_per_artifact_you_control::<1, 0>,
        "This creature gets +1/+0 for each artifact you control.",
    )],
    abilities: &[ability(
        Cost::sacrifice(1, targets::filters::creature),
        regenerate::this_effect,
        "Sacrifice a creature: Regenerate this creature.",
    )],
    ..oracle::NIM_SHAMBLER
};
