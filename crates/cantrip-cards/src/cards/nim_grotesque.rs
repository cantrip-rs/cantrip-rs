use cantrip_api::*;
use cantrip_mechanics::statics::itself;
use cantrip_mechanics::statics::plus_per_artifact_you_control;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, itself, plus_per_artifact_you_control::<1, 0>, "This creature gets +1/+0 for each artifact you control."),
    ],
    ..oracle::NIM_GROTESQUE
};
