use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Cat) }>,
        statics::plus_pt::<2, 1>,
        "Other Cats you control get +2/+1.",
    )],
    ..oracle::KING_OF_THE_PRIDE
};
