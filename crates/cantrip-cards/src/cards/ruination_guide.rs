use cantrip_api::*;
use cantrip_mechanics::{devoid, ingest, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ingest::TRIGGER],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_colorless_creatures_you_control,
        statics::plus_pt::<1, 0>,
        "Other colorless creatures you control get +1/+0.",
    )],
    ..oracle::RUINATION_GUIDE
};
