use cantrip_api::*;
use cantrip_mechanics::statics::{have_double_strike, itself_with_metalcraft};
use cantrip_oracle as oracle;

/// Metalcraft (CR 207.2c) on the creature's own static ability: "This creature has double strike as long as you control three or more
/// artifacts" (CR 613.1f, 702.4).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself_with_metalcraft, have_double_strike, "Metalcraft \u{2014} This creature has double strike as long as you control three or more artifacts.")],
    ..oracle::AURIOK_EDGEWRIGHT
};
