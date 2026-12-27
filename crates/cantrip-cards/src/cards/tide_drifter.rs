use cantrip_api::*;
use cantrip_mechanics::{devoid, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_colorless_creatures_you_control,
        statics::plus_pt::<0, 1>,
        "Other colorless creatures you control get +0/+1.",
    )],
    ..oracle::TIDE_DRIFTER
};
