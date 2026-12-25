use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_metalcraft, plus_pt};
use cantrip_oracle as oracle;

/// Metalcraft (CR 207.2c) on the creature's own static ability: "This creature gets +1/+0 as long as you control three or more artifacts"
/// (CR 613.4c). Its "can't be blocked" is printed on the card itself, so it is in the oracle.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, itself_with_metalcraft, plus_pt::<1, 0>, "Metalcraft \u{2014} This creature gets +1/+0 as long as you control three or more artifacts.")],
    ..oracle::VEDALKEN_INFILTRATOR
};
