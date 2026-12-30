use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Dragon) }>,
        statics::plus_pt::<3, 3>,
        "Dragon creatures you control get +3/+3.",
    )],
    ..oracle::CRUCIBLE_OF_FIRE
};
