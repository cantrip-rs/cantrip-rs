use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_metalcraft, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, itself_with_metalcraft, plus_pt::<2, 2>, "Metalcraft \u{2014} This creature gets +2/+2 as long as you control three or more artifacts.")],
    ..oracle::RAZORFIELD_RHINO
};
