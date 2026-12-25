use cantrip_api::*;
use cantrip_mechanics::{protection, statics::itself_with_metalcraft};
use cantrip_oracle as oracle;

/// Metalcraft (CR 207.2c) on the creature's own static ability: "This creature has protection from each color as long as you control
/// three or more artifacts" (CR 613.1f, 702.16).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_with_metalcraft,
        protection::from_each_color_apply,
        "Metalcraft \u{2014} This creature has protection from each color as long as you control three or more artifacts.",
    )],
    ..oracle::ETCHED_CHAMPION
};
