use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, itself_with_metalcraft};
use cantrip_oracle as oracle;

/// Metalcraft (CR 207.2c) on the creature's own static ability: "This creature has flying as long as you control three or more
/// artifacts" (CR 613.1f, 702.9). The Glider is an artifact itself, so it counts toward the three.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself_with_metalcraft, have_flying, "Metalcraft \u{2014} This creature has flying as long as you control three or more artifacts.")],
    ..oracle::SNAPSAIL_GLIDER
};
