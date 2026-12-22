use cantrip_api::*;
use cantrip_mechanics::statics::other_artifact_creatures_you_control;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, other_artifact_creatures_you_control, plus_pt::<1, 1>, "Other artifact creatures you control get +1/+1."),
    ],
    ..oracle::CHIEF_OF_THE_FOUNDRY
};
