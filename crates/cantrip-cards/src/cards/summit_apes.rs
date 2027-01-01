use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{have_menace, itself_while_you_control_a};
use cantrip_oracle as oracle;

/// "As long as you control a Mountain, this creature has menace." (CR 604.2, 613.1f, 702.111): asked whenever characteristics are
/// computed, so it counts only as blockers are declared (the ruling, 2010-03-01).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_control_a::<{ lands::sub(Subtype::Mountain) }>,
        have_menace,
        "As long as you control a Mountain, this creature has menace.",
    )],
    ..oracle::SUMMIT_APES
};
