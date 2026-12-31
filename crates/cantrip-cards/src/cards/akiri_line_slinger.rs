use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_per_artifact_you_control::<1, 0>,
        "Akiri gets +1/+0 for each artifact you control.",
    )],
    ..oracle::AKIRI_LINE_SLINGER
};
