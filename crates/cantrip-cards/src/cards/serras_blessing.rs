use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, your_creatures};
use cantrip_oracle as oracle;

/// "Creatures you control have vigilance." A static ability (CR 604.1) that grants a keyword in layer 6 (CR 613.1f, 702.20). It
/// applies at any moment to whatever its text indicates (CR 611.3a), for as long as the Blessing is on the battlefield (CR 611.3b),
/// to creatures under its controller's control (CR 109.5).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creatures, have_vigilance, "Creatures you control have vigilance.")],
    ..oracle::SERRAS_BLESSING
};
