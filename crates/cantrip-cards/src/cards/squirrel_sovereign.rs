use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Other Squirrels you control get +1/+1." (CR 613.4c, 205.3m).
    statics: &[static_ability(Layer::PtModify, other_of_subtype_you_control::<{ lands::sub(Subtype::Squirrel) }>, plus_pt::<1, 1>, "Other Squirrels you control get +1/+1.")],
    ..oracle::SQUIRREL_SOVEREIGN
};
