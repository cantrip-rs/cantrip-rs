use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, other_creatures_you_control};
use cantrip_oracle as oracle;

/// Flying and vigilance are core keywords. "Other creatures you control have vigilance" is given in layer 6 (CR 613.1f) to
/// the other creatures its controller has, not to Serra's Guardian itself.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_creatures_you_control, have_vigilance, "Other creatures you control have vigilance.")],
    ..oracle::SERRAS_GUARDIAN
};
