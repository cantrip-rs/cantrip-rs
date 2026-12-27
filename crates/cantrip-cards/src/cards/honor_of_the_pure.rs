use cantrip_api::*;
use cantrip_mechanics::statics::{colored_creatures_you_control, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, colored_creatures_you_control::<{ Color::White as u8 }>, plus_pt::<1, 1>, "White creatures you control get +1/+1.")],
    ..oracle::HONOR_OF_THE_PURE
};
